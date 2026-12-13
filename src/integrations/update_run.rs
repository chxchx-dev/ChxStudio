//! Checks for and applies the signed update of this installation, for the CLI and for Studio.
//!
//! Stable and dev are separate installs: this build only updates inside its own line (see
//! [`Channel`]). The signature, SHA-256, archive, drain and rollback rules live in `self_update`;
//! this module adds the pieces around them: stopping the node while files change and bringing it
//! back afterwards.

use super::self_update::{self as upd, GitHub};
use super::studio_update::Channel;
use std::path::PathBuf;

/// What a run found or did.
#[derive(Debug)]
pub enum Outcome {
    UpToDate(String),
    /// A newer signed release exists; nothing was changed.
    Available {
        version: String,
        file: String,
    },
    Applied(Applied),
}

#[derive(Clone, Debug)]
pub struct Applied {
    pub version: String,
    pub lines: Vec<String>,
    pub backup: PathBuf,
    /// The program to start again: the same file this one was started from, now the new version.
    pub restart: PathBuf,
}

/// Whether this installation can update itself: a Linux x86_64 install with a signing key.
pub fn can_apply() -> Result<(), String> {
    upd::platform_supported(std::env::consts::OS, std::env::consts::ARCH)?;
    upd::install_dir()?;
    crate::features::connection::load()
        .trusted_key()
        .ok_or("Esta versión no trae clave de firma.")?;
    Ok(())
}

/// Looks for a newer signed release of this build's own channel and, with `apply`, installs it.
/// Blocking: run it off the UI thread.
pub fn run(apply: bool) -> Result<Outcome, String> {
    let current = env!("CARGO_PKG_VERSION");
    let work = crate::features::project_profiles::application_home()
        .ok_or("No se pudo resolver la carpeta de ChxStudio.")?
        .join("manager")
        .join("update");
    let source = GitHub {
        dev: Channel::current() == Channel::Dev,
    };
    let Some(offer) = upd::check(
        &source,
        &work,
        current,
        crate::features::connection::load().trusted_key(),
    )?
    else {
        return Ok(Outcome::UpToDate(current.to_owned()));
    };
    if !apply {
        return Ok(Outcome::Available {
            version: offer.manifest.version.clone(),
            file: offer.file.clone(),
        });
    }
    upd::platform_supported(std::env::consts::OS, std::env::consts::ARCH)?;
    let install = upd::install_dir()?;
    // After the swap the running file is the backed-up one, so remember where to start from now.
    let restart = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_name().map(|name| install.join(name)))
        .unwrap_or_else(|| install.join("chxstudio-gui"));
    let was_running = node_is_running();
    let outcome = upd::apply(
        &offer,
        &source,
        &install,
        &work,
        &drain_node,
        &upd::answers_with,
    );
    if was_running {
        restart_node();
    }
    Ok(Outcome::Applied(Applied {
        version: offer.manifest.version,
        lines: outcome?,
        backup: install.join(".update-backup"),
        restart,
    }))
}

#[cfg(feature = "node")]
fn node_is_running() -> bool {
    super::node_link::endpoint().is_some()
}

#[cfg(not(feature = "node"))]
fn node_is_running() -> bool {
    false
}

/// Lets running jobs finish before files change: with any running it refuses, it never cancels them.
#[cfg(feature = "node")]
fn drain_node() -> Result<(), String> {
    use super::node_link;
    let Some(endpoint) = node_link::endpoint() else {
        return Ok(());
    };
    let running = node_link::status(&endpoint)?.jobs.running;
    if running > 0 {
        return Err(format!(
            "Hay {running} trabajo(s) en curso. Espera a que terminen (o cancélalos tú) y repite."
        ));
    }
    node_link::stop(&endpoint)?;
    for _ in 0..50 {
        if node_link::endpoint().is_none() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    Err("El nodo no terminó de detenerse.".to_owned())
}

#[cfg(not(feature = "node"))]
fn drain_node() -> Result<(), String> {
    Ok(())
}

/// Starts the node again with the new program: through its service when it has one.
#[cfg(feature = "node")]
fn restart_node() {
    use super::{node_process, user_service as svc};
    let managed = svc::current_setup(crate::features::connection::node_port())
        .map(|setup| svc::is_installed(&svc::plan(&setup)))
        .unwrap_or(false);
    if managed && cfg!(target_os = "linux") {
        let _ = std::process::Command::new("systemctl")
            .args(["--user", "restart", svc::NAME])
            .status();
    } else if let Err(error) = node_process::start() {
        eprintln!("No pude volver a iniciar el nodo: {error}");
    }
}

#[cfg(not(feature = "node"))]
fn restart_node() {}
