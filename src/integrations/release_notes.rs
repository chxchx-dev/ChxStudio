//! The "Novedades" of a build: the notes of its own GitHub release, reduced to what a person using
//! the app notices (`feat`, `fix`, `perf`). Everything else in the commit log (chores, CI, docs,
//! tests, the private admin tooling) stays out of the dialog.
use super::chat_bridge::run_short;
use super::executable_search::agent_path;
use std::process::Command;
use std::time::Duration;

/// Commit types shown to the person using the app.
const VISIBLE_TYPES: &[&str] = &["feat", "fix", "perf"];
/// Scopes that never reach the notes, whatever their type.
const HIDDEN_SCOPES: &[&str] = &["dev-admin"];

/// The tag a version is published under: `v0.7.4` (stable) or `dev-0.7.5-dev.8` (dev).
pub fn tag_for(version: &str) -> String {
    if version.contains("-dev.") {
        format!("dev-{version}")
    } else {
        format!("v{version}")
    }
}

/// Whether a bullet (`- feat(scope): text`) is something to show. Bullets that are not a
/// Conventional Commit are hidden: they say nothing a person using the app can act on.
fn shows(bullet: &str) -> bool {
    let subject = bullet.trim_start_matches(['-', '*', ' ']);
    let Some((head, _)) = subject.split_once(':') else {
        return false;
    };
    let head = head.trim_end_matches('!');
    let (kind, scope) = match head.split_once('(') {
        Some((kind, rest)) => (kind, rest.strip_suffix(')')),
        None => (head, None),
    };
    VISIBLE_TYPES.contains(&kind) && !scope.is_some_and(|scope| HIDDEN_SCOPES.contains(&scope))
}

/// The notes with the hidden bullets removed. Lines that are not bullets (intro, headings) stay.
/// When nothing visible is left, says so instead of showing an empty page.
pub fn visible(body: &str) -> String {
    let mut bullets = 0;
    let mut kept = 0;
    let lines: Vec<&str> = body
        .lines()
        .filter(|line| {
            let is_bullet = line.trim_start().starts_with("- ");
            if is_bullet {
                bullets += 1;
                let keep = shows(line);
                kept += usize::from(keep);
                return keep;
            }
            true
        })
        .collect();
    let mut text = lines.join("\n");
    if bullets > 0 && kept == 0 {
        text.push_str("\n\n_Esta versión no trae cambios visibles para quien usa la app._");
    }
    text
}

/// The `body` of a `releases/tags/<tag>` API answer.
pub fn parse_body(json: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|_| "GitHub devolvió una respuesta que no se entiende.".to_owned())?;
    if let Some(message) = value.get("message").and_then(|m| m.as_str()) {
        return Err(if message == "Not Found" {
            "Esta versión no tiene un release publicado en GitHub.".to_owned()
        } else {
            format!("GitHub respondió: {message}")
        });
    }
    value
        .get("body")
        .and_then(|body| body.as_str())
        .map(str::to_owned)
        .ok_or_else(|| "El release no trae notas.".to_owned())
}

/// The notes of `version`, ready to render. Blocking: run it off the UI thread.
pub fn fetch(version: &str) -> Result<String, String> {
    let source = crate::features::connection::load();
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/tags/{}",
        source.owner(),
        source.repository(),
        tag_for(version)
    );
    let mut curl = Command::new("curl");
    curl.env("PATH", agent_path()).args([
        "--silent",
        "--show-error",
        "--proto",
        "=https",
        "--max-time",
        "15",
        "--header",
        "Accept: application/vnd.github+json",
        &url,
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
    parse_body(&output).map(|body| visible(&body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_follows_the_channel_of_the_version() {
        assert_eq!(tag_for("0.7.4"), "v0.7.4");
        assert_eq!(tag_for("0.7.5-dev.8"), "dev-0.7.5-dev.8");
    }

    #[test]
    fn only_what_a_person_notices_is_shown() {
        let body = "Build experimental.\n\nCambios:\n\n\
            - feat(studio): añade Novedades\n\
            - fix: corrige el guardado\n\
            - perf(chat): abre más rápido\n\
            - chore(release): 0.7.5-dev.8\n\
            - ci: ajusta workflows\n\
            - docs: actualiza README\n\
            - test(packaging): pruebas\n\
            - feat(dev-admin): ganchos privados\n\
            - feat!: cambia el formato\n\
            - corrige algo sin tipo";
        let shown = visible(body);
        assert!(shown.contains("Build experimental."));
        for kept in ["Novedades", "guardado", "más rápido", "cambia el formato"] {
            assert!(shown.contains(kept), "falta {kept}");
        }
        for hidden in ["chore", "ci:", "docs", "test(", "dev-admin", "sin tipo"] {
            assert!(!shown.contains(hidden), "sobra {hidden}");
        }
    }

    #[test]
    fn a_release_with_nothing_visible_says_so() {
        let shown = visible("Cambios:\n\n- chore: limpia\n- ci: ajusta");
        assert!(shown.contains("no trae cambios visibles"));
        assert!(!shown.contains("limpia"));
    }

    #[test]
    fn the_body_comes_out_of_the_api_answer() {
        assert_eq!(
            parse_body(r#"{"body":"- feat: algo"}"#).unwrap(),
            "- feat: algo"
        );
        assert!(
            parse_body(r#"{"message":"Not Found"}"#)
                .unwrap_err()
                .contains("no tiene un release")
        );
        assert!(parse_body("no es json").is_err());
        assert!(parse_body(r#"{"tag_name":"v1"}"#).is_err());
    }
}
