#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum HomeCheck {
    #[default]
    Unknown,
    Ok,
    Failed(String),
}

impl HomeCheck {
    #[must_use = "the check is only built"]
    pub fn from_error(error: Option<String>) -> Self {
        error.map_or(Self::Ok, Self::Failed)
    }

    #[must_use = "the state is only read"]
    pub const fn state(&self, has_users: bool) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Failed(_) => "error",
            Self::Ok if has_users => "available",
            Self::Ok => "none",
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
