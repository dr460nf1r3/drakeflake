//! A question of a page. It runs on its own thread, and its end always reaches the page, also after
//! a cancel, a panic or a reload. Only a page whose target was left hears nothing, since it was reset.

mod request;

use core::fmt;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_flake::Target;
pub use request::Request;

use super::ids::{QuestionNumber, Sequence};
use super::job::Job;
use super::launch::launch;
use super::{Hub, HubError, Mailboxes};

static QUESTIONS: Sequence = Sequence::new();

/// A question that was asked. Only [`Request`] can use it.
#[derive(Debug, Default)]
#[must_use = "without the ticket the answer is dropped"]
pub struct Ticket {
    number: QuestionNumber,
    token: CancelToken,
}

/// The end of a question. Only [`Request`] can open it.
#[derive(Debug, Clone)]
pub struct Reply<T, E> {
    number: QuestionNumber,
    result: Result<T, Unanswered<E>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unanswered<E> {
    NoTarget,
    /// By the user or a reload.
    Stopped,
    Crashed,
    Failed(E),
}

/// Posts when it goes away, which a panic and a thread that cannot start do as well.
struct Owed<T, E, P: FnOnce(&Mailboxes, Reply<T, E>)> {
    job: Job,
    /// Taken when it posts.
    post: Option<P>,
    number: QuestionNumber,
    result: Result<T, Unanswered<E>>,
}

impl Hub {
    /// For what is read from the loaded flake. A reload stops it.
    pub(super) fn ask_about_target<T, E>(
        self: &Arc<Self>,
        name: &str,
        work: impl FnOnce(&Job, &Target) -> Result<T, E> + Send + 'static,
        post: impl FnOnce(&Mailboxes, Reply<T, E>) + Send + 'static,
    ) -> Ticket
    where
        T: Send + 'static,
        E: fmt::Display + Send + 'static,
    {
        start(name, Job::of_target(self), post, |job| {
            let target = job.target.as_ref().ok_or(Unanswered::NoTarget)?;
            work(job, target).map_err(Unanswered::Failed)
        })
    }

    /// For all else, such as this machine or a server. It goes on over a change of the target.
    pub(super) fn ask<T, E>(
        self: &Arc<Self>,
        name: &str,
        work: impl FnOnce(&Job) -> Result<T, E> + Send + 'static,
        post: impl FnOnce(&Mailboxes, Reply<T, E>) + Send + 'static,
    ) -> Ticket
    where
        T: Send + 'static,
        E: fmt::Display + Send + 'static,
    {
        start(name, Job::of_nothing(self), post, |job| {
            work(job).map_err(Unanswered::Failed)
        })
    }

    /// For what no page waits for. It goes on over a reload. Without a target it does nothing.
    pub(super) fn tell_about_target(
        self: &Arc<Self>,
        name: &str,
        work: impl FnOnce(&Job, &Target) + Send + 'static,
    ) {
        let job = Job::told_of_target(self);

        launch(self, name, move |_| {
            if let Some(target) = &job.target {
                work(&job, target);
            }
        });
    }
}

impl<T, E, P> Owed<T, E, P>
where
    E: fmt::Display,
    P: FnOnce(&Mailboxes, Reply<T, E>),
{
    fn settle(mut self, name: &str, work: impl FnOnce(&Job) -> Result<T, Unanswered<E>>) {
        self.result = work(&self.job).map_err(|error| {
            if self.job.token.is_cancelled() {
                Unanswered::Stopped
            } else {
                log::warn!("{name}: {error}");
                error
            }
        });
    }
}

impl<T, E, P: FnOnce(&Mailboxes, Reply<T, E>)> Drop for Owed<T, E, P> {
    fn drop(&mut self) {
        let reply = Reply {
            number: self.number,
            result: core::mem::replace(&mut self.result, Err(Unanswered::Crashed)),
        };

        if let Some(post) = self.post.take() {
            self.job.post(|mail| post(mail, reply));
        }
    }
}

impl<E: fmt::Display> fmt::Display for Unanswered<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTarget => HubError::NoTarget.fmt(f),
            Self::Stopped => f.write_str("The flake was read again in the meantime. Try again."),
            Self::Crashed => f.write_str("This ended without an answer. The Console says why."),
            Self::Failed(error) => error.fmt(f),
        }
    }
}

fn start<T, E>(
    name: &str,
    job: Job,
    post: impl FnOnce(&Mailboxes, Reply<T, E>) + Send + 'static,
    work: impl FnOnce(&Job) -> Result<T, Unanswered<E>> + Send + 'static,
) -> Ticket
where
    T: Send + 'static,
    E: fmt::Display + Send + 'static,
{
    let ticket = Ticket {
        number: QuestionNumber::issue(&QUESTIONS),
        token: job.token.clone(),
    };

    let hub = Arc::clone(&job.hub);
    let owed = Owed {
        job,
        post: Some(post),
        number: ticket.number,
        result: Err(Unanswered::Crashed),
    };

    let label = name.to_owned();
    launch(&hub, name, move |_| owed.settle(&label, work));
    ticket
}

#[cfg(test)]
mod tests;
