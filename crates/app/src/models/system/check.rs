use core::fmt;

#[derive(Debug)]
pub enum TargetError {
    NoFlake,
    Host(drakeflake_flake::FlakeError),
    Managed(drakeflake_file::FileError),
}

impl fmt::Display for TargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFlake => f.write_str("The flake path is empty."),
            Self::Host(error) => error.fmt(f),
            Self::Managed(error) => error.fmt(f),
        }
    }
}

/// `Display` shows the inner message, so the inner cause comes next in the chain.
impl core::error::Error for TargetError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoFlake => None,
            Self::Host(error) => error.source(),
            Self::Managed(error) => error.source(),
        }
    }
}

pub fn check_target(flake: &str, host: &str, managed: &str) -> Result<(), TargetError> {
    if flake.is_empty() {
        return Err(TargetError::NoFlake);
    }

    if !host.is_empty() {
        drakeflake_flake::validate_host(host).map_err(TargetError::Host)?;
    }

    if !managed.is_empty() {
        drakeflake_file::resolve_managed_path(
            None,
            Some(managed),
            drakeflake_config::LayoutMode::Single,
        )
        .map_err(TargetError::Managed)?;
    }

    Ok(())
}
