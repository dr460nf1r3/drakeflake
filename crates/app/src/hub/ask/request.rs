use core::fmt;

use super::{Reply, Ticket, Unanswered};

/// What a page waits for, and why its last question has no answer. `J` tells apart the questions
/// of a page that asks one at a time.
#[derive(Debug)]
pub struct Request<J = ()> {
    asked: Option<Asked<J>>,
    failed: Option<J>,
    error: String,
}

#[derive(Debug)]
struct Asked<J> {
    job: J,
    ticket: Ticket,
    cancelled: bool,
}

impl<J> Default for Request<J> {
    fn default() -> Self {
        Self {
            asked: None,
            failed: None,
            error: String::new(),
        }
    }
}

impl<J: Copy> Request<J> {
    /// Takes the place of a question that still runs.
    pub fn ask(&mut self, job: J, ticket: Ticket) {
        self.reset();
        self.asked = Some(Asked {
            job,
            ticket,
            cancelled: false,
        });
    }

    pub const fn is_running(&self) -> bool {
        self.asked.is_some()
    }

    pub fn job(&self) -> Option<J> {
        self.asked.as_ref().map(|asked| asked.job)
    }

    /// The question runs until its end arrives, so no second one overlaps it.
    pub fn cancel(&mut self) {
        if let Some(asked) = &mut self.asked {
            asked.cancelled = true;
            asked.ticket.token.cancel();
        }
    }

    /// Cancels, and drops the answer and the error.
    pub fn reset(&mut self) {
        self.cancel();
        self.asked = None;
        self.clear_error();
    }

    /// `None` for the answer to an older question, and after a cancel, which is no error.
    pub fn settle<T, E>(&mut self, reply: Reply<T, E>) -> Option<(J, Result<T, Unanswered<E>>)> {
        let Asked {
            job,
            cancelled,
            ticket: _,
        } = self
            .asked
            .take_if(|asked| asked.ticket.number == reply.number)?;

        (!cancelled).then_some((job, reply.result))
    }

    /// As [`Self::settle`], and keeps the error.
    pub fn answer<T, E>(&mut self, reply: Reply<T, E>) -> Option<T>
    where
        E: fmt::Display,
    {
        let (job, result) = self.settle(reply)?;

        result.map_err(|error| self.fail(job, &error)).ok()
    }

    pub fn fail(&mut self, job: J, error: &impl ToString) {
        self.failed = Some(job);
        self.error = error.to_string();
    }

    /// The question that `error` is about.
    pub const fn failed(&self) -> Option<J> {
        self.failed
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn clear_error(&mut self) {
        self.failed = None;
        self.error.clear();
    }

    /// Asks nobody and gives the reply that ends the question.
    #[cfg(test)]
    pub fn pretend<T, E>(&mut self, job: J, result: Result<T, Unanswered<E>>) -> Reply<T, E> {
        let number = super::QuestionNumber::issue(&super::QUESTIONS);
        let ticket = Ticket {
            number,
            ..Ticket::default()
        };

        self.ask(job, ticket);
        Reply { number, result }
    }
}

#[cfg(test)]
impl<T, E> Reply<T, E> {
    pub fn into_result(self) -> Result<T, Unanswered<E>> {
        self.result
    }
}
