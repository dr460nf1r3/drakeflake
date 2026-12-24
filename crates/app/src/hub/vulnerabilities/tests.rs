use drakeflake_flake::FlakeError;

use super::*;
use crate::hub::try_package::BuildError;

#[test]
fn a_cancel_while_vulnix_is_built_counts_as_one() {
    let build = |error: ExecError| {
        ScanError::Tool(ToolError::Build {
            name: "vulnix",
            source: BuildError::Build(FlakeError::Exec(error)),
        })
    };

    assert!(build(ExecError::Cancelled(None)).is_cancelled());
    assert!(!build(ExecError::Failed("no route".to_owned())).is_cancelled());
    assert!(ScanError::Vulnix(VulnixError::Run(ExecError::Cancelled(None))).is_cancelled());
}
