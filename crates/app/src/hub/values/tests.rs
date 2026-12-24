use super::*;
use crate::hub::LoadGeneration;
use crate::hub::ids::HomeEpoch;

fn request(name: &str, input: &str) -> CheckRequest {
    CheckRequest {
        setting: OptionName::from(name).into(),
        input: input.to_owned(),
        nix_value: input.to_owned(),
    }
}

fn in_gaming(mut request: CheckRequest) -> CheckRequest {
    request.setting.specialisation = Some("gaming".parse().unwrap());
    request
}

/// The worker runs on its own thread and posts nothing to wait on, so this polls for at most five seconds.
fn first_posts<T>(take: impl Fn() -> Vec<T>) -> Vec<T> {
    for _ in 0_u32..200_u32 {
        let posted = take();

        if !posted.is_empty() {
            return posted;
        }

        std::thread::sleep(core::time::Duration::from_millis(25));
    }

    Vec::new()
}

#[test]
fn only_the_newest_check_per_option_runs() {
    let pending = vec![
        (LoadGeneration::from(1), request("a", "old a")),
        (LoadGeneration::from(1), request("b", "b")),
        (LoadGeneration::from(2), request("a", "new a")),
        (LoadGeneration::from(2), request("c", "c")),
        (LoadGeneration::from(2), in_gaming(request("a", "gaming a"))),
    ];

    let kept: Vec<(LoadGeneration, OptionName, String)> =
        newest_by_key(pending, |(_, request)| &request.setting)
            .into_iter()
            .map(|(generation, request)| (generation, request.setting.option, request.input))
            .collect();

    assert_eq!(
        kept,
        vec![
            (LoadGeneration::from(1), "b".into(), "b".to_owned()),
            (LoadGeneration::from(2), "a".into(), "new a".to_owned()),
            (LoadGeneration::from(2), "c".into(), "c".to_owned()),
            (LoadGeneration::from(2), "a".into(), "gaming a".to_owned()),
        ]
    );
    assert_eq!(newest_by_key(Vec::<u32>::new(), |item| item).len(), 0);
}

#[test]
fn the_newest_home_manager_epoch_of_a_value_wins() {
    let value = |epoch: u64, name: &str| ValueRequest {
        generation: LoadGeneration::from(1),
        epoch: HomeEpoch::from(epoch),
        name: name.into(),
    };

    let kept = newest_by_key(
        vec![value(1, "a"), value(1, "b"), value(2, "a")],
        |request| &request.name,
    );

    assert_eq!(kept, vec![value(1, "b"), value(2, "a")]);
}

#[test]
fn only_expressions_get_a_syntax_check() {
    assert_eq!(
        expression_syntax_error(&Context::system(), "typed:{ a = ;"),
        None
    );
    assert!(expression_syntax_error(&Context::system(), "expression:{ a = ;").is_some());
}

#[test]
fn a_check_without_a_system_fails_instead_of_staying_pending() {
    let hub = Arc::new(Hub::default());
    request_check(&hub, request("a.b", "1"));

    let posted = first_posts(|| hub.mail.changes.take());

    let [
        ChangesMsg::Checked {
            setting,
            input,
            result,
        },
    ] = posted.as_slice()
    else {
        panic!("expected one finished check, got {} messages", posted.len());
    };

    assert_eq!((setting.option.as_str(), input.as_str()), ("a.b", "1"));
    assert!(matches!(result, Err(EvalError::NoTarget)), "{result:?}");
}

#[test]
fn a_package_without_a_system_fails_instead_of_staying_pending() {
    let hub = Arc::new(Hub::default());
    request_package(&hub, PackageAttr::from("hello"));

    let posted = first_posts(|| hub.mail.packages.take());
    let [PackagesMsg::Details { attr, result }] = posted.as_slice() else {
        panic!("expected one package answer, got {} messages", posted.len());
    };

    assert_eq!(attr.as_str(), "hello");
    assert!(matches!(result, Err(EvalError::NoTarget)), "{result:?}");
}

#[test]
fn a_value_without_a_system_fails_instead_of_staying_pending() {
    let hub = Arc::new(Hub::default());
    request_value(&hub, OptionName::from("a.b"));

    let posted = first_posts(|| hub.mail.options.take());
    let [
        OptionsMsg::Value {
            name,
            result,
            generation: _,
        },
    ] = posted.as_slice()
    else {
        panic!("expected one value answer, got {} messages", posted.len());
    };

    assert_eq!(name.as_str(), "a.b");
    assert!(matches!(result, Err(EvalError::NoTarget)), "{result:?}");
    assert_eq!(hub.mail.home.take().len(), 1);
}
