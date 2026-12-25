use core::cell::RefCell;

use super::*;

/// What a window that knows only `known` is asked, one request after the other.
fn asked(request: &OpenRequest, known: impl Fn(&OpenRequest) -> bool) -> Vec<OpenRequest> {
    let seen: RefCell<Vec<OpenRequest>> = RefCell::default();

    ask(request, |sent| {
        RefCell::borrow_mut(&seen).push(sent.clone());
        known(sent).then_some(()).ok_or(SendError::Refused)
    })
    .unwrap();

    seen.into_inner()
}

#[test]
fn a_window_of_an_older_version_still_comes_to_the_front() {
    let request = OpenRequest {
        section: Some(Section::Settings),
        option: Some("services.openssh.enable".parse().unwrap()),
        token: Some("token".to_owned()),
        ..OpenRequest::default()
    };

    assert_eq!(
        asked(&request, |_| true).as_slice(),
        core::slice::from_ref(&request)
    );

    let page = OpenRequest {
        option: None,
        ..request.clone()
    };

    assert_eq!(
        asked(&request, |sent| sent.option.is_none()),
        [request.clone(), page.clone()]
    );

    let front = OpenRequest {
        section: None,
        ..page.clone()
    };

    assert_eq!(
        asked(&request, |sent| sent.section.is_none()),
        [request, page, front]
    );
}

#[test]
fn only_a_refusal_is_asked_again() {
    let tries = core::cell::Cell::new(0_u32);

    let answer = ask(&Section::Inputs.into(), |_| {
        tries.set(tries.get() + 1);
        Err(SendError::NoWindow(io::Error::other("no socket")))
    });

    assert!(matches!(answer, Err(SendError::NoWindow(_))));
    assert_eq!(tries.get(), 1);
}

#[test]
fn a_started_window_gets_the_whole_request() {
    assert_eq!(variables(&OpenRequest::default()).count(), 0);

    let request = OpenRequest {
        section: Some(Section::Fleet),
        target: Some("Servers".to_owned()),
        specialisation: Some("gaming".to_owned()),
        option: Some("services.openssh.enable".parse().unwrap()),
        package: Some("firefox".parse().unwrap()),
        home_user: Some("alice".to_owned()),
        token: Some("token".to_owned()),
    };

    assert_eq!(
        variables(&request).collect::<Vec<_>>(),
        [
            ("DRAKEFLAKE_SECTION", "fleet"),
            ("DRAKEFLAKE_TARGET", "Servers"),
            ("DRAKEFLAKE_SPECIALISATION", "gaming"),
            ("DRAKEFLAKE_OPTION", "services.openssh.enable"),
            ("DRAKEFLAKE_PACKAGE", "firefox"),
            ("DRAKEFLAKE_HOME_USER", "alice"),
            ("XDG_ACTIVATION_TOKEN", "token"),
        ]
    );
}
