use std::path::Path;

use serde_json::json;

use super::{BASE, page};
use crate::models::docs::{DocsModel, GuideError, ShownPage};
use crate::models::recorded;

const PAGE: &str = "# Title\n\nText.\n\n## Part\n\n```nix\n{ }\n```\n\n![A page](images/a.png)\n\n> [!WARNING]\n> Careful.\n";

#[test]
fn the_model_is_recorded() {
    let guide = tempfile::tempdir().unwrap();
    std::fs::write(
        guide.path().join("SUMMARY.md"),
        "# Using the app\n\n- [Options](options.md)\n",
    )
    .unwrap();

    let model = DocsModel::at(guide.path().to_path_buf());
    let shown = ShownPage {
        page: page("options.md", PAGE, Path::new(BASE)),
        error: "",
    };

    recorded::check(
        "docs",
        &[
            ("contents", model.contents()),
            ("page", json!(shown)),
            (
                "page",
                json!(ShownPage::failed("x".to_owned(), GuideError::NotAPage)),
            ),
        ],
    );
}
