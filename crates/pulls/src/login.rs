use core::fmt;
use core::time::Duration;

use drakeflake_exec::Context;

const TIMEOUT: Duration = Duration::from_secs(10);

/// A GitHub token. It never appears in a log, an argument or an error.
#[derive(Clone, PartialEq, Eq)]
struct Token(String);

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
                let token = captured.stdout().trim();

                if is_token(token) {
                    return Self {
                        token: Some(Token(token.to_owned())),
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

    /// The curl configuration for its standard input, since arguments show in the process list.
    pub(crate) fn curl_config(&self) -> Option<String> {
        self.token
            .as_ref()
            .map(|Token(token)| format!("header = \"Authorization: Bearer {token}\"\n"))
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(…)")
    }
}

/// Anything else could end the quoted value and add options to curl's configuration.
fn is_token(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

#[cfg(test)]
mod tests;
