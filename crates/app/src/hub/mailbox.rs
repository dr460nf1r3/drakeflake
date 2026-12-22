use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};

use qtbridge::QmlMethodInvoker;

use super::lock;

pub struct Mailbox<T> {
    queue: Mutex<Vec<T>>,
    invoker: Mutex<Option<QmlMethodInvoker>>,
    detached: AtomicBool,
    arrived: Condvar,
}

impl<T> std::fmt::Debug for Mailbox<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
            invoker: Mutex::new(None),
            detached: AtomicBool::new(false),
            arrived: Condvar::new(),
        }
    }
}

impl<T> Mailbox<T> {
    pub fn attach(&self, invoker: QmlMethodInvoker) {
        *lock(&self.invoker) = Some(invoker);
        self.wake();
    }

    pub fn post(&self, message: T) {
        // Relaxed: a post racing the detach only lands in the queue, which no invoker drains.
        if self.detached.load(Ordering::Relaxed) {
            return;
        }

        let was_empty = {
            let mut queue = lock(&self.queue);
            let was_empty = queue.is_empty();
            queue.push(message);
            was_empty
        };

        self.arrived.notify_all();

        if was_empty {
            self.wake();
        }
    }

    pub fn detach(&self) {
        self.detached.store(true, Ordering::Relaxed);

        lock(&self.invoker).take();
    }

    fn wake(&self) {
        if let Some(invoker) = lock(&self.invoker).as_ref() {
            invoker.invoke_method("drain");
        } else {
            log::debug!(
                "no model attached to the {} mailbox. The message stays queued",
                std::any::type_name::<T>()
            );
        }
    }

    pub fn take(&self) -> Vec<T> {
        std::mem::take(&mut *lock(&self.queue))
    }

    /// Lets a test wait for a worker without polling. An empty result means the time ran out.
    #[cfg(test)]
    pub fn wait_take(&self, timeout: std::time::Duration) -> Vec<T> {
        let (mut queue, _timeout) = self
            .arrived
            .wait_timeout_while(lock(&self.queue), timeout, |queue| queue.is_empty())
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        std::mem::take(&mut *queue)
    }
}

#[cfg(test)]
mod tests;
