use super::SystemModel;
use crate::hub;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum HomeCheck {
    #[default]
    Unknown,
    Ok,
    Failed(String),
}

impl From<Option<String>> for HomeCheck {
    fn from(error: Option<String>) -> Self {
        error.map_or(Self::Ok, Self::Failed)
    }
}

impl HomeCheck {
    #[must_use = "the state is only read"]
    pub const fn state(&self, users: &[String]) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Failed(_) => "error",
            Self::Ok if users.is_empty() => "none",
            Self::Ok => "available",
        }
    }

    #[must_use = "the error is only read"]
    pub fn error(&self) -> &str {
        match self {
            Self::Failed(error) => error,
            Self::Unknown | Self::Ok => "",
        }
    }
}

impl SystemModel {
    pub(super) fn choose_home_user(&mut self, user: String) {
        if !self.home_users.contains(&user) {
            log::warn!("ignoring unknown home manager user {user:?}");
            return;
        }

        if self.home_user.as_ref() != Some(&user) {
            log::info!("home manager user selected: {user}");
            self.home_user = Some(user.clone());
            hub::home::select_user(&self.hub, user.into());
            self.state_changed();
        }
    }
}
