use std::time::Instant;

use drakeflake_config::{BadPullSetting, PullCheck, PullRequests};
use drakeflake_exec::unix_now;
use drakeflake_pulls::Closed;

use super::PullsModel;
use crate::hub::{LoginUse, pulls};

impl PullsModel {
    pub(super) fn settings_now(&self) -> PullRequests {
        self.config.read(|config| config.pull_requests.clone())
    }

    pub(super) fn start_check(&mut self, closed: Closed) {
        self.tried = Some(Instant::now());
        self.checking
            .ask((), pulls::check(&self.hub, closed, self.login_use()));
    }

    pub(super) fn start_if_due(&mut self) -> bool {
        let due = self.is_due();

        if due {
            log::debug!("a check of the pull requests is due");
            self.start_check(Closed::Skip);
        }

        due
    }

    /// Whether a check without the user is due.
    fn is_due(&self) -> bool {
        let settings = self.settings_now();
        let every = settings.every();
        let tried_lately = self.tried.is_some_and(|at| at.elapsed() < every);

        if settings.check == PullCheck::Off
            || self.checking.is_running()
            || tried_lately
            || self.limited_until > unix_now()
        {
            return false;
        }

        let oldest = unix_now().saturating_sub_unsigned(every.as_secs());

        self.sources.any_due(&self.pulls, oldest)
    }

    pub(super) fn login_use(&self) -> LoginUse {
        if self.settings_now().github_login {
            LoginUse::GithubCli
        } else {
            LoginUse::Anonymous
        }
    }

    pub(super) fn store_check(&self, name: &str) -> Result<(), BadPullSetting> {
        let check = name.parse()?;
        log::info!("pull request check set to {name}");
        self.config
            .update(|config| config.pull_requests.check = check);

        Ok(())
    }

    pub(super) fn store_minutes(&self, minutes: i32) -> Result<(), BadPullSetting> {
        let mut settings = self.settings_now();
        settings.set_minutes(u32::try_from(minutes).or(Err(BadPullSetting::Minutes))?)?;
        log::info!("pull request check interval set to {minutes} minutes");
        self.config.update(|config| config.pull_requests = settings);

        Ok(())
    }
}

/// Empty when it worked, as QML expects it.
pub fn refusal(result: Result<(), BadPullSetting>) -> String {
    result
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default()
}
