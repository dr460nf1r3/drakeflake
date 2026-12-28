#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::panic::resume_unwind;
use std::sync::Mutex;

use drakeflake_exec::lock;

/// Empties the queue when an item panics, so the other workers stop after their current item.
struct StopOnPanic<'a, T>(&'a Mutex<VecDeque<T>>);

impl<T> Drop for StopOnPanic<'_, T> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            lock(self.0).clear();
        }
    }
}

/// A panicking item unwinds out of `par_map` once every worker has stopped.
pub fn par_map<T, R>(items: Vec<T>, threads: usize, work: impl Fn(usize, T) -> R + Sync) -> Vec<R>
where
    T: Send,
    R: Send,
{
    let count = items.len();
    let queue = Mutex::new(items.into_iter().enumerate().collect::<VecDeque<_>>());

    let joined: Vec<_> = std::thread::scope(|scope| {
        let handles: Vec<_> = core::iter::repeat_with(|| {
            scope.spawn(|| {
                let _stop = StopOnPanic(&queue);
                let mut done = Vec::new();

                loop {
                    let next = lock(&queue).pop_front();
                    let Some((index, item)) = next else {
                        break done;
                    };

                    done.push((index, work(index, item)));
                }
            })
        })
        .take(threads.clamp(1, count.max(1)))
        .collect();

        handles
            .into_iter()
            .map(std::thread::ScopedJoinHandle::join)
            .collect()
    });

    let mut done = Vec::with_capacity(count);

    for worker in joined {
        match worker {
            Ok(results) => done.extend(results),
            Err(panic) => resume_unwind(panic),
        }
    }

    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}
