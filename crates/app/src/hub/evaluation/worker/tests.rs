use std::sync::mpsc::{Receiver, Sender, channel};

use super::*;
use crate::hub::{OptionsMsg, PackagesMsg};

const WAIT: Duration = Duration::from_secs(10);

enum Ask {
    /// Tells the test which numbers were answered together.
    Tell(u32, Sender<Vec<u32>>),
    /// Tells that it began, then waits.
    Hold(Sender<Vec<u32>>, Receiver<()>),
    Panic,
}

fn answer(_job: &Job<'_>, asked: Vec<Ask>) {
    let mut together = Vec::new();
    let mut told = None;

    for ask in asked {
        match ask {
            Ask::Tell(number, tell) => {
                together.push(number);
                told = Some(tell);
            }
            Ask::Hold(tell, held) => {
                tell.send(Vec::new()).unwrap();
                held.recv_timeout(WAIT).unwrap();
            }
            Ask::Panic => panic!("the answer panics"),
        }
    }

    if let Some(tell) = told {
        tell.send(together).unwrap();
    }
}

fn worker(idle: Duration) -> Worker<Ask> {
    Worker {
        idle,
        ..Worker::new("test", answer)
    }
}

/// Starts to answer and stays there until the sender is used.
fn hold(worker: &Worker<Ask>, hub: &Arc<Hub>, tell: &Sender<Vec<u32>>) -> Sender<()> {
    let (go_on, held) = channel();
    worker.ask(hub, Ask::Hold(tell.clone(), held));
    go_on
}

#[test]
fn questions_that_wait_are_answered_together() {
    let hub = Arc::new(Hub::default());
    let worker = worker(IDLE);
    let (tell, told) = channel();

    let go_on = hold(&worker, &hub, &tell);
    assert_eq!(told.recv_timeout(WAIT).unwrap(), Vec::<u32>::new());

    for number in 1..=3 {
        worker.ask(&hub, Ask::Tell(number, tell.clone()));
    }

    go_on.send(()).unwrap();
    assert_eq!(told.recv_timeout(WAIT).unwrap(), [1, 2, 3]);
}

#[test]
fn questions_of_an_older_load_are_dropped() {
    let hub = Arc::new(Hub::default());
    let worker = worker(IDLE);
    let (tell, told) = channel();

    let go_on = hold(&worker, &hub, &tell);
    told.recv_timeout(WAIT).unwrap();
    worker.ask(&hub, Ask::Tell(1, tell.clone()));
    hub.session().begin_load(None, |_| false);
    worker.ask(&hub, Ask::Tell(2, tell));

    go_on.send(()).unwrap();
    assert_eq!(told.recv_timeout(WAIT).unwrap(), [2]);
}

/// An idle worker ends at any moment, also between two questions.
#[test]
fn no_question_is_lost_when_the_worker_ends_or_panics() {
    let hub = Arc::new(Hub::default());
    let worker = worker(Duration::ZERO);
    let (tell, told) = channel();

    for number in 0..200 {
        worker.ask(&hub, Ask::Tell(number, tell.clone()));
        assert_eq!(told.recv_timeout(WAIT).unwrap(), [number]);
    }

    worker.ask(&hub, Ask::Panic);
    let deadline = std::time::Instant::now() + WAIT;

    // Questions asked before the thread is gone go down with it.
    loop {
        worker.ask(&hub, Ask::Tell(1, tell.clone()));

        if told.recv_timeout(Duration::from_millis(50)).is_ok() {
            break;
        }

        assert!(
            std::time::Instant::now() < deadline,
            "no new worker started"
        );
    }
}

#[test]
fn a_question_sent_while_the_worker_retires_is_still_handled() {
    let queue = Queue {
        sender: Mutex::new(None),
    };

    let question = |item: u32| Question {
        generation: LoadGeneration::default(),
        item,
    };

    let receiver = queue.send_or_start(question(1)).unwrap();
    assert_eq!(receiver.try_recv().unwrap().item, 1);

    assert!(queue.send_or_start(question(2)).is_none());
    assert_eq!(queue.retire(&receiver).unwrap().item, 2);
    assert!(queue.retire(&receiver).is_none());
    assert!(queue.send_or_start(question(3)).is_some());
}

/// The Packages page would show the details of a package of the system that was left.
#[test]
fn an_answer_never_arrives_behind_the_reset_of_the_next_load() {
    let hub = Arc::new(Hub::default());
    let nix = hub.nix();
    let job = Job::now(&hub, &nix);
    let (begun, begins) = channel();

    let load = {
        let hub = Arc::clone(&hub);
        move || {
            begun.send(()).unwrap();
            hub.session().begin_load(None, |_| false);
            hub.mail().packages.post(PackagesMsg::Reset);
        }
    };

    std::thread::scope(|scope| {
        job.post(|mail| {
            scope.spawn(load);
            begins.recv_timeout(WAIT).unwrap();

            // Long enough for a load that does not wait to post its reset.
            std::thread::sleep(Duration::from_millis(100));
            mail.packages.post(PackagesMsg::Sets(Vec::new()));
        });
    });

    job.post(|mail| mail.post_options(OptionsMsg::Reset));

    assert!(matches!(
        hub.mail().packages.take().as_slice(),
        [PackagesMsg::Sets(_), PackagesMsg::Reset]
    ));
    assert_eq!(hub.mail().options.take().len(), 0, "the load is over");
}
