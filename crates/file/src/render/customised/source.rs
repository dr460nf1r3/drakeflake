use std::collections::BTreeSet;

use drakeflake_render::{NixValue, render_list, render_string};
use drakeflake_state::{SourceChange, SourceRef, Upstream};

/// The attributes of the derivation, one line each.
pub fn source_lines(source: &SourceChange) -> Vec<String> {
    let Upstream::Github { repo, at } = &source.from;
    let argument = match at {
        SourceRef::Tag(_) => "tag",
        SourceRef::Commit(_) => "rev",
    };

    let field = |name: &str, value: &str| format!("  {name} = {};", render_string(value));

    vec![
        format!("version = {};", render_string(source.version.as_str())),
        "src = pkgs.fetchFromGitHub {".to_owned(),
        field("owner", repo.owner()),
        field("repo", repo.name()),
        field(argument, at.as_str()),
        field("hash", source.hash.as_str()),
        "};".to_owned(),
    ]
}

/// The patches of nixpkgs without the ones named in `dropped`.
pub fn kept_patches(dropped: &BTreeSet<String>) -> String {
    if dropped.is_empty() {
        return "(old.patches or [ ])".to_owned();
    }

    let names: Vec<NixValue> = dropped.iter().cloned().map(NixValue::Str).collect();

    format!(
        "(builtins.filter (patch: !(builtins.elem (patch.name or (baseNameOf (toString patch))) {})) (old.patches or [ ]))",
        render_list(&names)
    )
}
