use super::*;

#[test]
fn a_mailbox_without_a_model_just_queues() {
    let mailbox: Mailbox<u32> = Mailbox::default();
    mailbox.post(1);
    mailbox.post(2);
    assert_eq!(mailbox.take(), vec![1, 2]);
    assert_eq!(mailbox.take(), Vec::<u32>::new());
}

#[test]
fn posts_after_detach_are_dropped() {
    let mailbox: Mailbox<u32> = Mailbox::default();
    mailbox.post(1);
    mailbox.detach();
    mailbox.post(2);
    assert_eq!(mailbox.take(), vec![1]);
}

#[test]
fn a_waiting_take_wakes_on_a_post_from_another_thread() {
    let mailbox: std::sync::Arc<Mailbox<u32>> = std::sync::Arc::default();
    let sender = std::sync::Arc::clone(&mailbox);
    let worker = std::thread::spawn(move || sender.post(7));

    assert_eq!(
        mailbox.wait_take(core::time::Duration::from_secs(10)),
        vec![7]
    );
    worker.join().unwrap();
}

#[test]
fn a_waiting_take_gives_up_empty() {
    let mailbox: Mailbox<u32> = Mailbox::default();

    assert_eq!(
        mailbox.wait_take(core::time::Duration::from_millis(1)),
        Vec::<u32>::new()
    );
}
