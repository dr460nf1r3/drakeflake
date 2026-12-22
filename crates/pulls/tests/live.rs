//! Asks the real GitHub about a pull request that was merged long ago.

use std::collections::BTreeSet;

use drakeflake_exec::Context;
use drakeflake_pulls::{Github, Login, PullState, Repo};

#[test]
#[ignore = "needs the network and uses GitHub's request limit"]
fn an_old_merge_is_in_the_unstable_channel() {
    let exec = Context::system();
    let login = Login::anonymous();
    let github = Github::new(&exec, &login);
    let nixpkgs = Repo::nixpkgs();
    let channel = "nixos-unstable".to_owned();

    let pull = github.pull(&nixpkgs, 100_000).unwrap();
    let tips = github
        .tips(&nixpkgs, &BTreeSet::from([channel.clone()]))
        .unwrap();

    let PullState::Merged(commit) = pull.state else {
        panic!("not merged: {:?}", pull.state);
    };

    assert!(github.contains(&nixpkgs, &tips[&channel], &commit).unwrap());
}
