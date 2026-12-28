use thiserror::Error;

#[derive(Debug, Error)]
pub enum TargetError {
    #[error("The flake path is empty.")]
    NoFlake,
    #[error(transparent)]
    Host(drakeflake_flake::FlakeError),
    #[error(transparent)]
    Managed(drakeflake_file::FileError),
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
