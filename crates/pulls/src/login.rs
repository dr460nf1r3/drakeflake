use core::time::Duration;

use drakeflake_exec::Context;
use drakeflake_request::Token;

const TIMEOUT: Duration = Duration::from_secs(10);

/// How the requests identify themselves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Login {
    token: Option<Token>,
    /// Why the GitHub CLI gave no token. The requests go out without one then.
    problem: Option<String>,
}

impl Login {
    #[must_use = "only builds the login"]
    pub const fn anonymous() -> Self {
        Self {
            token: None,
            problem: None,
        }
    }

    /// Asks `gh` for its token. Nothing is stored.
    #[must_use = "the login is the only result"]
    pub fn github_cli(exec: &Context) -> Self {
        let answer = exec.probe("gh", ["auth", "token", "--hostname", "github.com"], TIMEOUT);

        let problem = match answer {
            Ok(captured) if captured.success() => {
                let token = Token::new(captured.stdout().trim());

                if token.is_some() {
                    return Self {
                        token,
                        problem: None,
                    };
                }

                "gh printed no usable token".to_owned()
            }
            Ok(_) => "gh is not logged in to github.com".to_owned(),
            Err(error) => error.to_string(),
        };

        Self {
            token: None,
            problem: Some(format!("Asked GitHub without a login: {problem}.")),
        }
    }

    pub(crate) fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub(crate) const fn token(&self) -> Option<&Token> {
        self.token.as_ref()
    }
}

#[cfg(test)]
mod tests;
