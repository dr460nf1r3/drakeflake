use zbus::Connection;
use zbus::fdo::DBusProxy;
use zbus::names::BusName;

const REGISTRAR: &str = "com.canonical.AppMenu.Registrar";

pub fn available() -> bool {
    // The labs.platform bar crashes without a display and the self-test inherits the session bus.
    if is_headless_qpa(&std::env::var("QT_QPA_PLATFORM").unwrap_or_default()) {
        log::debug!("no global menu without a display");
        return false;
    }

    match zbus::block_on(registrar_present()) {
        Ok(present) => {
            log::debug!("global menu registrar present: {present}");
            present
        }
        Err(err) => {
            log::debug!("no global menu: {err}");
            false
        }
    }
}

fn is_headless_qpa(platform: &str) -> bool {
    matches!(platform, "offscreen" | "minimal")
}

async fn registrar_present() -> zbus::Result<bool> {
    let connection = Connection::session().await?;
    let name = BusName::try_from(REGISTRAR)?;

    Ok(DBusProxy::new(&connection)
        .await?
        .name_has_owner(name)
        .await?)
}

#[cfg(test)]
mod tests;
