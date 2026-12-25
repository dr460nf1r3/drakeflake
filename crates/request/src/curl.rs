use core::time::Duration;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use drakeflake_exec::{Context, ExecError, Invocation};

use crate::error::{RequestError, answered};
use crate::token::Token;

const HTTPS: &str = "=https";
/// Time for curl to end by itself, so its message names the cause.
const GRACE: Duration = Duration::from_secs(10);
/// What the line after the answer may add to it.
const TRAILER_BYTES: usize = 4096;
const STATUSES_TIMEOUT: Duration = Duration::from_mins(2);
const UNEXPLAINED: &str = "no details";

/// One address to ask. It only uses https, follows no redirect and stops at its limits.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    url: &'a str,
    timeout: Duration,
    max_bytes: usize,
    schemes: &'static str,
    follow: bool,
    headers: &'a [&'a str],
    token: Option<&'a Token>,
    details: &'a [Detail],
}

/// Something to know besides the status and the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    Seconds,
    Header(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: String,
    /// Whether `body` is what the server sent. Else unreadable characters are replaced.
    pub is_utf8: bool,
    /// In the order of the request. Empty when the server did not say.
    pub details: Vec<String>,
}

impl<'a> Request<'a> {
    #[must_use = "nothing is sent yet"]
    pub const fn new(url: &'a str, timeout: Duration, max_bytes: usize) -> Self {
        Self {
            url,
            timeout,
            max_bytes,
            schemes: HTTPS,
            follow: false,
            headers: &[],
            token: None,
            details: &[],
        }
    }

    #[must_use = "nothing is sent yet"]
    pub const fn allow_http(mut self) -> Self {
        self.schemes = "=https,http";
        self
    }

    /// Follows redirects. A status that is no success is an error then.
    #[must_use = "nothing is sent yet"]
    pub const fn follow(mut self) -> Self {
        self.follow = true;
        self
    }

    /// They show in the process list, so a login goes into `token`.
    #[must_use = "nothing is sent yet"]
    pub const fn headers(mut self, headers: &'a [&'a str]) -> Self {
        self.headers = headers;
        self
    }

    #[must_use = "nothing is sent yet"]
    pub const fn token(mut self, token: Option<&'a Token>) -> Self {
        self.token = token;
        self
    }

    #[must_use = "nothing is sent yet"]
    pub const fn details(mut self, details: &'a [Detail]) -> Self {
        self.details = details;
        self
    }

    pub fn get(self, exec: &Context) -> Result<Answer, RequestError> {
        let limit = self.max_bytes.to_string();
        self.send(exec, &["--max-filesize", &limit].map(OsStr::new))
    }

    /// Writes the body to a file, also that of an error page.
    pub fn save(self, exec: &Context, to: &Path) -> Result<Answer, RequestError> {
        let limit = self.max_bytes.to_string();
        let args = ["--retry", "2", "--max-filesize", &limit, "-o"].map(OsStr::new);

        self.send(exec, &[&args[..], &[to.as_os_str()]].concat())
    }

    /// Asks for the headers alone, which are the body of the answer then.
    pub fn head(self, exec: &Context) -> Result<Answer, RequestError> {
        self.send(exec, &[OsStr::new("-I")])
    }

    fn send(self, exec: &Context, method: &[&OsStr]) -> Result<Answer, RequestError> {
        let mut args = hardened(self.schemes, self.timeout);
        let mut add = |more: &[&str]| args.extend(more.iter().map(OsString::from));

        if self.follow {
            add(&["--fail", "--location", "--max-redirs", "10"]);
        }

        for header in self.headers {
            add(&["-H", header]);
        }

        let config = self.token.map(Token::curl_config);

        if config.is_some() {
            add(&["--config", "-"]);
        }

        add(&["-w", &self.trailer()]);
        args.extend(method.iter().map(OsString::from));
        args.extend(["--", self.url].map(OsString::from));

        let mut invocation = Invocation::new("curl", args, self.timeout + GRACE)
            .failure(log::Level::Debug)
            .max_output(self.max_bytes.saturating_add(TRAILER_BYTES));

        if let Some(config) = &config {
            invocation = invocation.input(config);
        }

        let captured = answered(exec.run(invocation), UNEXPLAINED)?;
        let is_utf8 = captured.raw_stdout().is_none();

        self.read(captured.into_stdout(), is_utf8)
            .ok_or_else(|| RequestError::Failed("curl printed no status".to_owned()))
    }

    /// Goes on a line of its own, since the body may not end in one.
    fn trailer(self) -> String {
        self.details
            .iter()
            .fold("\n%{http_code}".to_owned(), |line, detail| match detail {
                Detail::Seconds => line + " %{time_total}",
                Detail::Header(name) => format!("{line} %header{{{name}}}"),
            })
    }

    fn read(self, mut body: String, is_utf8: bool) -> Option<Answer> {
        let trailer = body.split_off(body.rfind('\n').unwrap_or_default());
        let mut fields = trailer
            .trim_start()
            .splitn(self.details.len() + 1, ' ')
            .map(|field| field.trim_end().to_owned());

        Some(Answer {
            status: fields.next()?.parse().ok()?,
            body,
            is_utf8,
            details: self
                .details
                .iter()
                .map(|_| fields.next().unwrap_or_default())
                .collect(),
        })
    }
}

/// The status of each address, `None` without an answer. An error means that none answered.
pub fn statuses(exec: &Context, urls: &[String]) -> Result<Vec<Option<u16>>, RequestError> {
    let mut args = hardened(HTTPS, Duration::from_secs(30));

    args.extend(
        [
            "-I",
            "--parallel",
            "--parallel-max",
            "4",
            "-w",
            "%{urlnum} %{http_code}\n",
        ]
        .map(OsString::from),
    );

    for url in urls {
        args.extend(["-o", "/dev/null", "--url", url].map(OsString::from));
    }

    let captured =
        exec.run(Invocation::new("curl", args, STATUSES_TIMEOUT).failure(log::Level::Debug))?;

    let mut found = vec![None; urls.len()];

    for line in captured.stdout().lines() {
        let answer = line.split_once(' ').and_then(|(number, status)| {
            Some((number.parse::<usize>().ok()?, status.parse().ok()?))
        });

        // Curl prints 000 for no answer.
        if let Some((number, status @ 1..)) = answer
            && let Some(place) = found.get_mut(number)
        {
            *place = Some(status);
        }
    }

    if found.iter().any(Option::is_some) {
        Ok(found)
    } else {
        answered(Ok::<_, ExecError>(captured), UNEXPLAINED)?;
        Err(RequestError::Failed(UNEXPLAINED.to_owned()))
    }
}

/// `-q` comes first, so a ~/.curlrc cannot add a proxy login or follow redirects.
fn hardened(schemes: &str, timeout: Duration) -> Vec<OsString> {
    let seconds = timeout.as_secs().to_string();

    [
        "-q",
        "-sS",
        // Else brackets in an address stand for many addresses.
        "--globoff",
        "--proto",
        schemes,
        "--connect-timeout",
        "10",
        "--max-time",
        &seconds,
        "-A",
        "DrakeFlake",
    ]
    .map(OsString::from)
    .into()
}

#[cfg(test)]
mod tests;
