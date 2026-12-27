use super::Reporting;

macro_rules! operations {
    ($($operation:ident => $name:literal, $reporting:ident;)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Operation {
            $($operation,)+
        }

        impl Operation {
            #[cfg(test)]
            const ALL: &[Self] = &[$(Self::$operation,)+];

            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$operation => $name,)+
                }
            }

            pub(super) const fn reporting(self) -> Reporting {
                match self {
                    $(Self::$operation => Reporting::$reporting,)+
                }
            }
        }
    };
}

operations! {
    Apply => "apply", Shown;
    Save => "save", Shown;
    ReviewApply => "review-apply", Shown;
    Rebuild => "rebuild", Shown;
    Generation => "generation", Shown;
    Compare => "compare", Shown;
    DeleteGeneration => "delete-generation", Shown;
    Restore => "restore", Shown;
    Cleanup => "cleanup", Shown;
    UpdateLock => "update-lock", Shown;
    FixFlake => "fix-flake", Shown;
    ByHand => "by-hand", Shown;
    BuildLog => "build-log", Shown;
    UnitLog => "unit-log", Shown;
    Unit => "unit", Shown;
    OwnFiles => "own-files", Shown;
    GitFetch => "git-fetch", Shown;
    GitPull => "git-pull", Shown;
    UndoSave => "undo-save", Shown;
    TrackInGit => "git", Hidden;
    ImportCheck => "import-check", Hidden;
    GuidedUpdate => "guided-update", Shown;
    GuidedApply => "guided-apply", Shown;
    UndoUpdate => "undo-update", Shown;
    Impact => "impact", Shown;
    Customise => "customise", Shown;
    Image => "image", Shown;
    Vm => "vm", Shown;
    DevShell => "dev-shell", Shown;
    FleetReview => "fleet-review", Shown;
    FleetDeploy => "fleet-deploy", Shown;
    FleetUpkeep => "fleet-upkeep", Shown;
    FleetRollback => "fleet-rollback", Shown;
    FleetBootstrap => "fleet-bootstrap", Shown;
}

impl Operation {
    /// Only what Nix says about the configuration of this computer is explained.
    pub const fn runs_nix(self) -> bool {
        matches!(
            self,
            Self::Apply
                | Self::Save
                | Self::ReviewApply
                | Self::Rebuild
                | Self::Generation
                | Self::UpdateLock
                | Self::GuidedUpdate
                | Self::GuidedApply
                | Self::Impact
                | Self::Customise
                | Self::Image
                | Self::Vm
        )
    }
}

#[cfg(test)]
mod tests;
