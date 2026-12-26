use core::fmt::{self, Write as _};
use core::str::FromStr;

const SUFFIXES: [&str; 11] = [
    ".service",
    ".socket",
    ".target",
    ".timer",
    ".mount",
    ".automount",
    ".swap",
    ".path",
    ".slice",
    ".scope",
    ".device",
];
const MAX_CHARS: usize = 256;

/// Without them the session of the user ends or the network is gone.
const DISRUPTIVE: [&str; 13] = [
    "display-manager",
    "greetd",
    "sddm",
    "gdm",
    "lightdm",
    "dbus",
    "dbus-broker",
    "systemd-logind",
    "NetworkManager",
    "systemd-networkd",
    "wpa_supplicant",
    "iwd",
    "sshd",
];

/// The name of a systemd unit with a known suffix. It never starts with a dash or holds a space.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitName(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAUnit;

impl UnitName {
    #[must_use = "only reads the name"]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `sshd` and `service`.
    #[must_use = "only reads the name"]
    pub fn parts(&self) -> (&str, &str) {
        self.0.rsplit_once('.').unwrap_or((&self.0, ""))
    }

    /// `getty@.service` of `getty@tty1.service`.
    #[must_use = "only builds the name"]
    pub fn template(&self) -> Option<Self> {
        let (stem, kind) = self.parts();
        let (template, instance) = stem.split_once('@')?;

        (!instance.is_empty()).then(|| Self(format!("{template}@.{kind}")))
    }

    /// It cannot run without the name of an instance.
    #[must_use = "only reads the name"]
    pub fn is_template(&self) -> bool {
        self.parts().0.ends_with('@')
    }

    #[must_use = "only reads the name"]
    pub fn is_disruptive(&self) -> bool {
        DISRUPTIVE.contains(&self.parts().0)
    }

    /// The unit for the mount point `path`, escaped as `systemd-escape --path` does it.
    #[must_use = "only builds the name"]
    pub fn of_mount(path: &str) -> Self {
        let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();

        if parts.is_empty() {
            return Self("-.mount".to_owned());
        }

        let mut name = String::new();

        for (at, byte) in parts.join("/").bytes().enumerate() {
            let is_plain = byte.is_ascii_alphanumeric() || b":_.".contains(&byte);

            if byte == b'/' {
                name.push('-');
            } else if is_plain && (byte != b'.' || at > 0) {
                name.push(char::from(byte));
            } else {
                _ = write!(name, "\\x{byte:02x}");
            }
        }

        Self(name + ".mount")
    }
}

impl FromStr for UnitName {
    type Err = NotAUnit;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let chars_ok = text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ":_.@\\-".contains(ch));

        let suffix_ok = SUFFIXES
            .iter()
            .any(|suffix| text.len() > suffix.len() && text.ends_with(suffix));

        if chars_ok && suffix_ok && text.len() <= MAX_CHARS && !text.starts_with('-') {
            Ok(Self(text.to_owned()))
        } else {
            Err(NotAUnit)
        }
    }
}

impl fmt::Display for UnitName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for NotAUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("This is not a systemd unit name.")
    }
}

impl core::error::Error for NotAUnit {}

#[cfg(test)]
mod tests;
