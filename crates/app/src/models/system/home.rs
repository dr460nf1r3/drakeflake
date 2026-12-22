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
