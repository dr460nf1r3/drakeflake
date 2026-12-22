use std::path::Path;
use std::sync::Arc;

use drakeflake_fleet::{Journal, JournalRequest, NodeName, UnitName};

use super::status::write_ssh_config;
use super::{FleetMsg, FleetProblem, locate_colmena, supported_version};
use crate::hub::{Hub, HubError};

#[derive(Debug)]
pub struct NodeLog {
    pub node: String,
    pub unit: String,
    pub found: Result<Journal, FleetProblem>,
}

/// Reads the last `log_lines` journal lines of `unit` on `node` in the background. Both names
/// pass their checks first, since they end up in a command the node's shell runs.
pub fn read_journal(owner: &Arc<Hub>, node: &str, unit: &str) -> Result<(), HubError> {
    let name: NodeName = node
        .parse()
        .map_err(|_refused| HubError::invalid("This node name cannot be passed to colmena."))?;

    let unit_name: UnitName = unit
        .parse()
        .map_err(|_refused| HubError::invalid("This is not a systemd unit name."))?;

    let target = owner.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;
    let generation = owner.session().generation();

    owner.spawn_background("fleet-journal", move |hub, nix| {
        let settings = hub.session().fleet_settings();
        let _activity = hub.console().activity(
            "fleet-journal",
            format!(
                "Reading the log of {} on {}…",
                unit_name.as_str(),
                name.as_str()
            ),
        );

        let found = (|| {
            let colmena = locate_colmena(nix, hub.console(), &dir, settings.colmena_source)?
                .ok_or(FleetProblem::Missing)?;

            supported_version(nix, &colmena)?;

            let ssh_config = write_ssh_config(&settings);
            let request = JournalRequest {
                flake_dir: Path::new(&dir),
                node: &name,
                unit: &unit_name,
                lines: settings.clamped(drakeflake_config::FleetNumber::LogLines),
                timeout: settings.status_timeout(),
                ssh_config: ssh_config.as_deref(),
            };

            log::info!(
                "reading the journal of {} on {}",
                unit_name.as_str(),
                name.as_str()
            );
            colmena
                .journal(nix.context(), &request)
                .map_err(FleetProblem::Colmena)
        })();

        hub.session().post_if_current(generation, || {
            hub.mail().fleet.post(FleetMsg::Log(Box::new(NodeLog {
                node: name.as_str().to_owned(),
                unit: unit_name.as_str().to_owned(),
                found,
            })));
        });
    });

    Ok(())
}
