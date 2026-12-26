mod recorded;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_closure::{Closure, ClosureError};

use super::InstalledModel;
use crate::hub::{InstalledMsg, Unanswered};

fn filled() -> InstalledModel {
    let mut model = InstalledModel::default();
    let roots = vec![PathBuf::from("/run/system")];
    let read = model
        .request
        .pretend((), Ok(Some((roots, Arc::new(Closure::default())))));

    model.handle(InstalledMsg::Read(read));
    model
}

fn ends_with(model: &mut InstalledModel, end: Unanswered<ClosureError>) {
    let reply = model.request.pretend((), Err(end));
    model.handle(InstalledMsg::Read(reply));
}

#[test]
fn a_read_that_ended_early_does_not_empty_the_page() {
    let mut model = filled();
    let shown = Arc::clone(&model.closure);

    ends_with(&mut model, Unanswered::Stopped);

    assert!(Arc::ptr_eq(&model.closure, &shown));
    assert_eq!(model.roots.len(), 1);
    assert!(!model.loading());
    assert_eq!(
        model.error(),
        "The flake was read again in the meantime. Try again."
    );
}

#[test]
fn a_failed_read_empties_the_page() {
    let mut model = filled();

    ends_with(&mut model, Unanswered::Failed(ClosureError::NoSystem));

    assert_eq!(model.roots, Vec::<PathBuf>::new());
}
