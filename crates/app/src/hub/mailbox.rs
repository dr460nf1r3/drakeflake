use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(test)]
use std::sync::Condvar;
use std::sync::Mutex;

use super::lock;

type Wake = Box<dyn Fn() + Send + Sync>;

pub struct Mailbox<T> {
    queue: Mutex<Vec<T>>,
    wake: Mutex<Option<Wake>>,
    detached: AtomicBool,
    #[cfg(test)]
    arrived: Condvar,
}

impl<T> core::fmt::Debug for Mailbox<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Mailbox")
            .field("queued", &lock(&self.queue).len())
            .field("detached", &self.detached.load(Ordering::Relaxed))
            .finish_non_exhaustive()
    }
}

impl<T> Default for Mailbox<T> {
    fn default() -> Self {
        Self {
            queue: Mutex::new(Vec::new()),
            wake: Mutex::new(None),
            detached: AtomicBool::new(false),
            #[cfg(test)]
            arrived: Condvar::new(),
        }
    }
}

impl<T> Mailbox<T> {
    pub fn attach(&self, wake: Wake) {
        *lock(&self.wake) = Some(wake);
        self.wake();
    }

    pub fn post(&self, message: T) {
        // Relaxed: a post racing the detach only lands in the queue, which no model drains.
        if self.detached.load(Ordering::Relaxed) {
            return;
        }

        let was_empty = {
            let mut queue = lock(&self.queue);
            let was_empty = queue.is_empty();
            queue.push(message);
            was_empty
        };

        #[cfg(test)]
        self.arrived.notify_all();

        if was_empty {
            self.wake();
        }
    }

    pub fn detach(&self) {
        self.detached.store(true, Ordering::Relaxed);

        lock(&self.wake).take();
    }

    fn wake(&self) {
        if let Some(wake) = lock(&self.wake).as_ref() {
            wake();
        } else {
            log::debug!(
                "no model attached to the {} mailbox. The message stays queued",
                core::any::type_name::<T>()
            );
        }
    }

    pub fn take(&self) -> Vec<T> {
        core::mem::take(&mut *lock(&self.queue))
    }

    /// Lets a test wait for a worker without polling. An empty result means the time ran out.
    #[cfg(test)]
    pub fn wait_take(&self, timeout: core::time::Duration) -> Vec<T> {
        let (mut queue, _timeout) = self
            .arrived
            .wait_timeout_while(lock(&self.queue), timeout, |queue| queue.is_empty())
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        core::mem::take(&mut *queue)
    }
}

#[cfg(test)]
mod tests;
