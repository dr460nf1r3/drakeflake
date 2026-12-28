//! The interface `org.kde.krunner1`, as in `src/data/org.kde.krunner1.xml` of KRunner.

use core::time::Duration;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use drakeflake_exec::lock;
use drakeflake_open::{OpenRequest, open_manager};
use zbus::connection::Builder;
use zbus::{Variant, interface};

use crate::hit::Hit;
use crate::library::{Library, locate_active};
use crate::query::{Found, MIN_LETTERS, find};

const BUS_NAME: &str = "org.dr460nf1r3.drakeflake.krunner";
const PATH: &str = "/runner";
const COPY: &str = "copy";
/// D-Bus starts the program again for the next search, which takes a few milliseconds.
const IDLE: Duration = Duration::from_mins(1);

/// ID, title, icon, relevance of the group, relevance, and properties.
type Match = (
    String,
    String,
    &'static str,
    i32,
    f64,
    HashMap<&'static str, Variant<'static>>,
);

struct Runner {
    library: Arc<Library>,
    open: Box<dyn Fn(OpenRequest) + Send + Sync>,
    token: Mutex<Option<String>>,
    used: Arc<Mutex<Instant>>,
}

// In the order of the calls: KRunner sends the token right before `Run` and waits for neither.
#[interface(name = "org.kde.krunner1", spawn = false)]
impl Runner {
    fn actions(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        self.touch();
        vec![(COPY, "Copy Name", "edit-copy")]
    }

    fn config(&self) -> HashMap<&'static str, Variant<'static>> {
        self.touch();
        let letters = i32::try_from(MIN_LETTERS).unwrap_or(i32::MAX);

        HashMap::from([("MinLetterCount", Variant::from(letters))])
    }

    #[zbus(name = "Match")]
    fn find(&self, query: &str) -> Vec<Match> {
        self.touch();

        self.library
            .open()
            .map(|(index, pages)| find(&index, pages, query))
            .unwrap_or_default()
            .into_iter()
            .map(Match::from)
            .collect()
    }

    fn set_activation_token(&self, token: String) {
        *lock(&self.token) = Some(token);
    }

    async fn run(
        &self,
        match_id: &str,
        action_id: &str,
        #[zbus(connection)] connection: &zbus::Connection,
    ) {
        self.touch();
        let token = lock(&self.token).take();

        let hit: Hit = match match_id.parse() {
            Ok(hit) => hit,
            Err(error) => {
                drakeflake_log::warn!("ignoring the match {match_id:?}: {error}");
                return;
            }
        };

        match (action_id, hit.name()) {
            ("", _) => (self.open)(OpenRequest {
                token,
                ..hit.into()
            }),
            (COPY, Some(name)) => {
                if let Err(error) = copy(connection, name).await {
                    drakeflake_log::warn!("cannot copy {name}: {error}");
                }
            }
            _ => drakeflake_log::warn!("ignoring the action {action_id:?} of {match_id:?}"),
        }
    }

    #[expect(clippy::unused_self, reason = "the interface asks for the method")]
    const fn teardown(&self) {}
}

impl Runner {
    fn touch(&self) {
        *lock(&self.used) = Instant::now();
    }
}

impl From<Found> for Match {
    fn from(found: Found) -> Self {
        let actions = found.hit.name().map_or_else(Vec::new, |_| vec![COPY]);

        (
            found.hit.to_string(),
            found.title,
            found.hit.icon(),
            found.group,
            found.relevance,
            HashMap::from([
                ("subtext", Variant::from(found.subtext)),
                ("actions", Variant::from(actions)),
            ]),
        )
    }
}

pub fn serve() -> zbus::Result<()> {
    let used = Arc::new(Mutex::new(Instant::now()));

    let runner = Runner {
        library: Arc::new(Library::new(locate_active())),
        open: Box::new(open_manager),
        token: Mutex::default(),
        used: Arc::clone(&used),
    };

    let connection = zbus::block_on(
        Builder::session()
            .serve_at(PATH, runner)
            .name(BUS_NAME)
            .build(),
    )?;

    loop {
        let unused = lock(&used).elapsed();

        if unused >= IDLE {
            break;
        }

        std::thread::sleep(IDLE.saturating_sub(unused));
    }

    // Without the name the bus starts a new process for the next call instead of asking this one.
    zbus::block_on(async {
        connection.release_name(BUS_NAME).await?;
        connection.graceful_shutdown().await;
        Ok(())
    })
}

/// Wayland gives the clipboard only to a program with a focused window, so Plasma's own sets it.
async fn copy(connection: &zbus::Connection, name: &str) -> zbus::Result<()> {
    connection
        .call_method(
            Some("org.kde.klipper"),
            "/klipper",
            Some("org.kde.klipper.klipper"),
            "setClipboardContents",
            &(name,),
        )
        .await
        .map(drop)
}

#[cfg(test)]
mod tests;
