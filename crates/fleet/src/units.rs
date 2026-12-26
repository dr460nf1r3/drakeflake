//! What NixOS says a switch would do to the units of a node, from the lines of `dry-activate`.

use drakeflake_units::UnitName;

const STOP: &str = "would stop the following units: ";
const RESTART: &str = "would restart the following units: ";
const RELOAD: &str = "would reload the following units: ";
const START: &str = "would start the following units: ";
const KEPT: [&str; 2] = [
    "would NOT stop the following changed units: ",
    "would NOT restart the following changed units: ",
];
const CONTAINER: &str = "container@";
const SERVICE: &str = ".service";
const SOCKET: &str = ".socket";
/// Units whose restart can cut the SSH connection of the deploy.
const CONNECTION: [&str; 11] = [
    "sshd",
    "firewall.",
    "nftables.",
    "systemd-networkd.",
    "network-setup.",
    "network-addresses-",
    "NetworkManager.",
    "wpa_supplicant",
    "tailscaled.",
    "wireguard-",
    "wg-quick-",
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnitChanges {
    pub stop: Vec<UnitName>,
    pub restart: Vec<UnitName>,
    pub reload: Vec<UnitName>,
    pub start: Vec<UnitName>,
    pub kept: Vec<UnitName>,
}

impl UnitChanges {
    /// Reads what a node printed. Lines that name no units are left out.
    pub fn from_lines<'a>(output: impl IntoIterator<Item = &'a str>) -> Self {
        let mut changes = Self::default();

        for line in output {
            changes.observe(line);
        }

        changes.join_restarts();
        changes
    }

    /// NixOS restarts most services by a stop and a start, and one with a socket by a start of
    /// the socket, so such a unit is in two lists.
    fn join_restarts(&mut self) {
        let start = core::mem::take(&mut self.start);
        let socket_of = |unit: &UnitName| {
            unit.as_str()
                .strip_suffix(SERVICE)
                .map(|name| format!("{name}{SOCKET}"))
        };

        let (back, stop): (Vec<UnitName>, Vec<UnitName>) = core::mem::take(&mut self.stop)
            .into_iter()
            .partition(|unit| {
                let socket = socket_of(unit);

                start
                    .iter()
                    .any(|started| started == unit || socket.as_deref() == Some(started.as_str()))
            });

        self.start = start
            .into_iter()
            .filter(|unit| !back.contains(unit))
            .collect();
        self.stop = stop;

        for unit in back {
            if !self.restart.contains(&unit) {
                self.restart.push(unit);
            }
        }

        self.restart.sort_unstable();
    }

    fn observe(&mut self, text: &str) {
        let text = text.trim();
        let lists = [
            (STOP, &mut self.stop),
            (RESTART, &mut self.restart),
            (RELOAD, &mut self.reload),
            (START, &mut self.start),
        ];

        for (prefix, list) in lists {
            if let Some(names) = text.strip_prefix(prefix) {
                add(list, names);
                return;
            }
        }

        if let Some(names) = KEPT.iter().find_map(|prefix| text.strip_prefix(prefix)) {
            add(&mut self.kept, names);
        }
    }

    /// Units that are down for a moment or for good.
    fn interrupted(&self) -> impl Iterator<Item = &UnitName> {
        self.restart.iter().chain(&self.stop)
    }

    /// NixOS containers that go down with the switch, by container name.
    pub fn containers(&self) -> impl Iterator<Item = &str> {
        self.interrupted()
            .filter_map(|unit| unit.as_str().strip_prefix(CONTAINER)?.strip_suffix(SERVICE))
    }

    pub fn connection(&self) -> impl Iterator<Item = &UnitName> {
        self.interrupted().filter(|unit| {
            CONNECTION
                .iter()
                .any(|prefix| unit.as_str().starts_with(prefix))
        })
    }
}

fn add(list: &mut Vec<UnitName>, names: &str) {
    for unit in names
        .split(", ")
        .filter_map(|name| name.trim().parse().ok())
    {
        if !list.contains(&unit) {
            list.push(unit);
        }
    }
}

#[cfg(test)]
mod tests;
