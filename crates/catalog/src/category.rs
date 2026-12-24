use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Audio,
    Chat,
    Development,
    Education,
    Games,
    Graphics,
    Internet,
    Office,
    Science,
    System,
    Utilities,
    Video,
}

impl Category {
    /// Maps the names of the freedesktop menu specification.
    pub(crate) fn of(names: &[String]) -> Vec<Self> {
        let mut found: BTreeSet<Self> = names
            .iter()
            .filter_map(|name| match name.as_str() {
                "Audio" => Some(Self::Audio),
                "Chat" | "InstantMessaging" | "IRCClient" | "VideoConference" => Some(Self::Chat),
                "Development" => Some(Self::Development),
                "Education" => Some(Self::Education),
                "Game" => Some(Self::Games),
                "Graphics" => Some(Self::Graphics),
                "Network" => Some(Self::Internet),
                "Office" => Some(Self::Office),
                "Science" => Some(Self::Science),
                "Settings" | "System" => Some(Self::System),
                "Utility" => Some(Self::Utilities),
                "Video" => Some(Self::Video),
                _ => None,
            })
            .collect();

        if names.iter().any(|name| name == "AudioVideo")
            && !found.contains(&Self::Audio)
            && !found.contains(&Self::Video)
        {
            found.extend([Self::Audio, Self::Video]);
        }

        found.into_iter().collect()
    }
}

#[cfg(test)]
mod tests;
