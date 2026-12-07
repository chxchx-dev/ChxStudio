//! Checks the latest stable release and opens its platform installer or release notes.
use super::chat_bridge::run_short;
use super::executable_search::agent_path;
use std::cmp::Ordering;
use std::process::Command;
use std::time::Duration;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Info {
    /// The version this program is.
    pub current: String,
    /// The latest published release, without the leading `v`.
    pub latest: String,
    pub available: bool,
    /// True when this installation follows experimental releases from `vdev`.
    pub dev_channel: bool,
    /// The page of that release.
    pub url: String,
}

/// The page of the releases: the product's, or the ones the person chose in Ajustes → Conexión.
pub fn releases_url() -> String {
    let source = crate::features::connection::load();
    format!(
        "https://github.com/{}/{}/releases",
        source.owner(),
        source.repository()
    )
}

/// The tag a `releases/latest` redirect points at: `…/releases/tag/v0.6.3` → `v0.6.3`.
pub fn parse_tag(redirect: &str) -> Result<String, String> {
    let tag = redirect
        .trim()
        .split_once("/releases/tag/")
        .map(|(_, tag)| tag.trim_end_matches('/'))
        .filter(|tag| {
            !tag.is_empty()
                && tag.len() <= 64
                && tag
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
        })
        .ok_or("Todavía no hay una versión publicada.")?;
    Ok(tag.to_owned())
}

/// `major.minor.patch` and whether a pre-release suffix follows (`0.6.0a1`, `1.2.3-rc.1`).
fn parts(version: &str) -> Option<((u64, u64, u64), String)> {
    let version = version.trim().trim_start_matches('v');
    let numeric = version
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(version.len());
    let (numbers, suffix) = version.split_at(numeric);
    let mut fields = numbers.split('.');
    let mut next = || fields.next().and_then(|field| field.parse::<u64>().ok());
    let triple = (next()?, next()?, next()?);
    (fields.next().is_none()).then(|| (triple, suffix.trim_start_matches('-').to_owned()))
}

/// Whether `latest` is a newer version than `current`. A pre-release is older than its release.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let (Some((a, a_pre)), Some((b, b_pre))) = (parts(latest), parts(current)) else {
        return false;
    };
    match a.cmp(&b) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => match (a_pre.is_empty(), b_pre.is_empty()) {
            (true, false) => true,
            (false, true) => false,
            (true, true) => false,
            (false, false) => pre_release_newer(&a_pre, &b_pre),
        },
    }
}

/// Orders pre-release suffixes the way semver does: dot-separated fields, numbers compared as
/// numbers (`dev.10` is newer than `dev.9`) and a numeric field older than a textual one.
fn pre_release_newer(latest: &str, current: &str) -> bool {
    let mut a = latest.split('.');
    let mut b = current.split('.');
    loop {
        match (a.next(), b.next()) {
            (None, None) => return false,
            (Some(_), None) => return true,
            (None, Some(_)) => return false,
            (Some(x), Some(y)) => {
                let order = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(x), Ok(y)) => x.cmp(&y),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => x.cmp(y),
                };
                if order != Ordering::Equal {
                    return order == Ordering::Greater;
                }
            }
        }
    }
}

/// What the check says, given where the latest release's tag came from. Tests give it directly.
pub fn check_with(
    current: &str,
    latest_tag: impl FnOnce() -> Result<String, String>,
) -> Result<Info, String> {
    check_with_releases_url(current, latest_tag, releases_url())
}

fn check_with_releases_url(
    current: &str,
    latest_tag: impl FnOnce() -> Result<String, String>,
    base_url: String,
) -> Result<Info, String> {
    check_with_channel(current, latest_tag, base_url, false)
}

fn check_with_channel(
    current: &str,
    latest_tag: impl FnOnce() -> Result<String, String>,
    base_url: String,
    dev_channel: bool,
) -> Result<Info, String> {
    let tag = latest_tag()?;
    let latest = if dev_channel {
        tag.strip_prefix("dev-").unwrap_or(&tag)
    } else {
        tag.trim_start_matches('v')
    }
    .to_owned();
    Ok(Info {
        current: current.to_owned(),
        available: is_newer(&latest, current),
        dev_channel,
        url: format!("{base_url}/tag/{tag}"),
        latest,
    })
}

fn installed_channel() -> Option<String> {
    let executable = std::env::current_exe().ok()?;
    for directory in executable.ancestors() {
        for marker_name in [".chxchx-install", ".chxchx-msi"] {
            let marker = directory.join(marker_name);
            let Ok(contents) = std::fs::read_to_string(marker) else {
                continue;
            };
            if let Some(channel) = contents
                .lines()
                .find_map(|line| line.strip_prefix("channel="))
            {
                return Some(channel.to_owned());
            }
        }
    }
    None
}

/// The permanent release tag named by `vdev/Cargo.toml`.
pub(crate) fn latest_dev_tag() -> Result<String, String> {
    let releases = releases_url();
    let path = releases
        .strip_prefix("https://github.com/")
        .and_then(|path| path.strip_suffix("/releases"))
        .ok_or("La conexión no apunta a un repositorio GitHub válido.")?;
    let (owner, repository) = path
        .split_once('/')
        .ok_or("La conexión no apunta a un repositorio GitHub válido.")?;
    let valid_part = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    };
    if !valid_part(owner) || !valid_part(repository) {
        return Err("La conexión no apunta a un repositorio GitHub válido.".into());
    }
    let cache_buster = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let url = format!(
        "https://raw.githubusercontent.com/{owner}/{repository}/vdev/Cargo.toml?t={cache_buster}"
    );
    let mut curl = Command::new("curl");
    curl.env("PATH", agent_path()).args([
        "--fail",
        "--location",
        "--silent",
        "--show-error",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--max-time",
        "15",
        "--output",
        "-",
    ]);
    curl.arg(&url);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        curl.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let (code, output) = run_short(curl, Duration::from_secs(20))
        .map_err(|_| "No se pudo consultar la rama vdev; revisa tu conexión.".to_owned())?;
    if code != 0 {
        return Err("No se pudo consultar la rama vdev; revisa tu conexión.".into());
    }
    let version = output
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "version").then(|| value.trim().trim_matches('"'))
        })
        .ok_or("La rama vdev no declara una versión.")?;
    let (core, sequence) = version
        .split_once("-dev.")
        .ok_or("La rama vdev no declara una versión X.Y.Z-dev.N válida.")?;
    let valid_core = core.split('.').count() == 3
        && core
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    if !valid_core || sequence.is_empty() || !sequence.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("La rama vdev no declara una versión X.Y.Z-dev.N válida.".into());
    }
    Ok(format!("dev-{version}"))
}

/// The tag of the latest release, read from the redirect of `releases/latest`. Blocking.
fn latest_tag() -> Result<String, String> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let mut curl = Command::new("curl");
    curl.env("PATH", agent_path()).args([
        "--head",
        "--silent",
        "--show-error",
        "--proto",
        "=https",
        "--max-time",
        "15",
        "--output",
        null,
        "--write-out",
        "%{redirect_url}",
        &format!("{}/latest", releases_url()),
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        curl.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let (code, output) = run_short(curl, Duration::from_secs(25)).map_err(|_| {
        "No se pudo consultar GitHub (¿hay conexión? ¿está instalado curl?).".to_owned()
    })?;
    if code != 0 {
        return Err("No se pudo consultar GitHub; revisa tu conexión.".to_owned());
    }
    parse_tag(&output)
}

/// Whether a newer release is published. Blocking: run it off the UI thread.
pub fn check() -> Result<Info, String> {
    let current = env!("CARGO_PKG_VERSION");
    if installed_channel().as_deref() == Some("dev") {
        check_with_channel(current, latest_dev_tag, releases_url(), true)
    } else {
        check_with(current, latest_tag)
    }
}

/// Installer asset names match packaging/release_assets.py.
fn installer_asset(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("windows", "x86_64") => Some("chxstudio-windows-x86_64.msi"),
        ("macos", "aarch64") => Some("chxstudio-installer-macos-arm64.dmg"),
        ("macos", "x86_64") => Some("chxstudio-installer-macos-x86_64.dmg"),
        ("linux", "x86_64") => Some("chxstudio-installer-linux-x86_64.tar.gz"),
        _ => None,
    }
}

pub fn has_installer() -> bool {
    installer_asset(std::env::consts::OS, std::env::consts::ARCH).is_some()
}

fn release_tag<'a>(base: &str, url: &'a str) -> Result<&'a str, String> {
    url.strip_prefix(&format!("{base}/tag/"))
        .filter(|tag| parse_tag(url).is_ok_and(|parsed| parsed == *tag) && parts(tag).is_some())
        .ok_or_else(|| "La dirección de la descarga no es de los releases del proyecto.".into())
}

fn installer_url(base: &str, url: &str, os: &str, arch: &str) -> Result<String, String> {
    let tag = release_tag(base, url)?;
    let asset = installer_asset(os, arch).ok_or("No hay un instalador para esta plataforma.")?;
    Ok(format!("{base}/download/{tag}/{asset}"))
}

pub fn open_download(info: &Info, installer: bool) -> Result<(), String> {
    let base = releases_url();
    let url = if installer {
        installer_url(
            &base,
            &info.url,
            std::env::consts::OS,
            std::env::consts::ARCH,
        )?
    } else {
        release_tag(&base, &info.url)?;
        info.url.clone()
    };
    super::system_open::open_url(&url)
}

#[cfg(test)]
#[path = "studio_update_tests.rs"]
mod tests;
