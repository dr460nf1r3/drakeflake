use super::{InputKind, LockedInput, Pin, is_full_rev};

const NIXPKGS: &str = "nixpkgs";
const GITHUB: &str = "https://github.com/";

/// The nixpkgs of a system for another flake, so both use the same packages of the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedNixpkgs {
    /// For `flake.nix`, with the branch.
    pub url: String,
    /// Exactly the locked revision.
    pub locked: String,
}

impl SharedNixpkgs {
    /// `None` when nixpkgs is a local folder or comes from a place that another flake cannot name.
    #[must_use = "only reads the inputs"]
    pub fn of(inputs: &[LockedInput]) -> Option<Self> {
        let input = inputs.iter().find(|input| input.name == NIXPKGS)?;

        if input.kind == InputKind::Tarball {
            return Some(Self {
                url: input.remote.clone()?,
                locked: input.locked_url.clone()?,
            });
        }

        let repository = input.web_url.as_deref()?.strip_prefix(GITHUB)?;
        let rev = input.rev.as_deref().filter(|rev| is_full_rev(rev))?;
        let address = format!("github:{repository}");

        let url = match (&input.pin, input.reference.as_deref()) {
            (Pin::Fixed(fixed), _) => format!("{address}/{fixed}"),
            (Pin::Floating, Some(branch)) => format!("{address}/{branch}"),
            (Pin::Floating, None) => address.clone(),
        };

        Some(Self {
            url,
            locked: format!("{address}/{rev}"),
        })
    }
}

#[cfg(test)]
mod tests;
