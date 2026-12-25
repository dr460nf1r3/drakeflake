//! One thread per kind of question. It starts with the first question and ends when it is idle.

use core::time::Duration;
use std::sync::{Arc, Mutex, mpsc};

use drakeflake_flake::{Nix, Target};

use crate::hub::ids::LoadGeneration;
use crate::hub::{Hub, Mailboxes, lock};

const IDLE: Duration = Duration::from_secs(60);

pub struct Worker<T> {
    name: &'static str,
    idle: Duration,
    answer: fn(&Job<'_>, Vec<T>),
    queue: Arc<Queue<T>>,
}

/// The load that some questions belong to.
pub struct Job<'a> {
    pub hub: &'a Hub,
    /// Cancelled by the next load.
    pub nix: Nix,
    pub target: Option<Target>,
    pub generation: LoadGeneration,
}

struct Question<T> {
    generation: LoadGeneration,
    item: T,
}

struct Queue<T> {
    sender: Mutex<Option<mpsc::Sender<Question<T>>>>,
}

impl<T: Send + 'static> Worker<T> {
    /// `answer` gets everything that was asked while it worked on the questions before.
    pub fn new(name: &'static str, answer: fn(&Job<'_>, Vec<T>)) -> Self {
        Self {
            name,
            idle: IDLE,
            answer,
            queue: Arc::new(Queue {
                sender: Mutex::new(None),
            }),
        }
    }

    /// A question is dropped when another load begins before its answer.
    pub fn ask(&self, owner: &Arc<Hub>, item: T) {
        let generation = owner.session().generation();
        let Some(receiver) = self.queue.send_or_start(Question { generation, item }) else {
            return;
        };

        let queue = Arc::clone(&self.queue);
        let (answer, idle) = (self.answer, self.idle);

        owner.spawn_persistent(self.name, move |hub, nix| {
            while let Some(first) = queue.next(&receiver, idle) {
                // Taken before the load is read, so no question is newer than the job.
                let mut asked = vec![first];
                asked.extend(receiver.try_iter());
                let job = Job::now(hub, nix);

                let items: Vec<T> = asked
                    .into_iter()
                    .filter(|question| question.generation == job.generation)
                    .map(|question| question.item)
                    .collect();

                if !items.is_empty() {
                    answer(&job, items);
                }
            }
        });
    }
}

impl<'a> Job<'a> {
    fn now(hub: &'a Hub, nix: &Nix) -> Self {
        hub.session().read(|state| Self {
            hub,
            nix: nix.with_cancel(state.load.child()),
            target: state.target.clone(),
            generation: state.generation,
        })
    }

    /// Posts nothing once another load began. A load begins only after `post` ended, so its
    /// resets always follow the answers about the load before.
    pub fn post(&self, post: impl FnOnce(&Mailboxes)) {
        if !self
            .hub
            .session()
            .post_if_current(self.generation, || post(self.hub.mail()))
        {
            log::debug!("an answer about the previous load is dropped");
        }
    }
}

impl<T> Queue<T> {
    #[expect(
        clippy::significant_drop_tightening,
        reason = "the slot stays locked until the new worker is registered"
    )]
    fn send_or_start(&self, question: Question<T>) -> Option<mpsc::Receiver<Question<T>>> {
        let mut slot = lock(&self.sender);

        let question = match slot.as_ref() {
            Some(sender) => match sender.send(question) {
                Ok(()) => return None,
                Err(mpsc::SendError(question)) => {
                    log::debug!("the worker is gone, starting a new one");
                    question
                }
            },
            None => question,
        };

        let (sender, receiver) = mpsc::channel();

        sender.send(question).ok();
        *slot = Some(sender);
        Some(receiver)
    }

    fn next(&self, receiver: &mpsc::Receiver<Question<T>>, idle: Duration) -> Option<Question<T>> {
        match receiver.recv_timeout(idle) {
            Ok(question) => Some(question),
            Err(mpsc::RecvTimeoutError::Timeout) => self.retire(receiver),
            Err(mpsc::RecvTimeoutError::Disconnected) => None,
        }
    }

    /// A question sent between the timeout and this call is returned for the worker to handle.
    fn retire(&self, receiver: &mpsc::Receiver<Question<T>>) -> Option<Question<T>> {
        let mut slot = lock(&self.sender);
        let question = receiver.try_recv().ok();

        if question.is_none() {
            *slot = None;
        }

        question
    }
}

#[cfg(test)]
mod tests;
