//! What the program asks the system bus itself as it starts.

use std::time::Duration;
use tokio::runtime::Runtime;

/// How long the system bus may take to say whether a tool can be installed.
const PROBE: Duration = Duration::from_secs(3);

/// Whether the system can install a package for a missing tool: PackageKit runs on the system
/// bus, or the bus would start it. Asked once, as the program starts.
pub(super) fn can_install(runtime: &Runtime) -> bool {
    runtime.block_on(async {
        match tokio::time::timeout(PROBE, packagekit_answers()).await {
            Ok(Ok(answers)) => answers,
            Ok(Err(error)) => {
                log::debug!("no system bus to install a tool through: {error}");
                false
            }
            Err(_elapsed) => {
                log::warn!("the system bus did not answer; no tool will be offered for install");
                false
            }
        }
    })
}

async fn packagekit_answers() -> zbus::Result<bool> {
    const NAME: &str = "org.freedesktop.PackageKit";
    let connection = zbus::Connection::system().await?;
    let bus = zbus::fdo::DBusProxy::new(&connection).await?;
    let activatable = bus.list_activatable_names().await?;
    if activatable.iter().any(|name| name.as_str() == NAME) {
        return Ok(true);
    }
    Ok(bus
        .name_has_owner(zbus::names::BusName::try_from(NAME)?)
        .await?)
}
