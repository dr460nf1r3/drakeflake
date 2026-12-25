use drakeflake_render::{OptionName, render_attr_name, split_option_name};

/// The secret `sops.secrets.<name>` of the system or of a Home Manager user.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SecretName {
    pub user: Option<String>,
    pub name: String,
}

impl SecretName {
    pub fn new(user: Option<&str>, name: &str) -> Self {
        Self {
            user: user.map(ToOwned::to_owned),
            name: name.to_owned(),
        }
    }

    pub fn entry(&self) -> OptionName {
        let secret = format!("sops.secrets.{}", render_attr_name(&self.name));

        OptionName::from(match &self.user {
            Some(user) => format!("home-manager.users.{}.{secret}", render_attr_name(user)),
            None => secret,
        })
    }

    pub fn option(&self, leaf: &str) -> OptionName {
        OptionName::from(format!("{}.{leaf}", self.entry()))
    }

    /// The secret an option belongs to, with the rest of its name. The rest is empty for the entry.
    pub fn of(option: &OptionName) -> Option<(Self, String)> {
        let parts = split_option_name(option.as_str());

        let (user, secret) = match parts.as_slice() {
            [first, users, user, rest @ ..] if first == "home-manager" && users == "users" => {
                (Some(user.as_str()), rest)
            }
            system => (None, system),
        };

        match secret {
            [sops, secrets, name, leaf @ ..] if sops == "sops" && secrets == "secrets" => {
                Some((Self::new(user, name), leaf.join(".")))
            }
            _ => None,
        }
    }
}

/// The value that makes an option read the system secret `name`.
pub fn path_expression(name: &str) -> String {
    format!("config.sops.secrets.{}.path", render_attr_name(name))
}

/// The system secret whose path an expression is, when it is nothing else.
pub fn used_secret(expression: &str) -> Option<String> {
    match split_option_name(expression.trim()).as_slice() {
        [config, sops, secrets, name, path]
            if config == "config" && sops == "sops" && secrets == "secrets" && path == "path" =>
        {
            Some(name.clone())
        }
        _ => None,
    }
}
