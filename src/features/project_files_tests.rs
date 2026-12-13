use super::*;

static NEXT_FIXTURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        // The clock alone can repeat on Windows, so parallel tests need a counter too.
        // macOS temp folders live under `/var`, a link to `/private/var`: backups refuse paths with links,
        // so the fixture uses the real path there (Windows keeps its plain paths: `canonicalize` adds `\\?\`).
        let base = if cfg!(target_os = "macos") {
            std::env::temp_dir()
                .canonicalize()
                .unwrap_or_else(|_| std::env::temp_dir())
        } else {
            std::env::temp_dir()
        };
        let path = base.join(format!(
            "chxchx-editor-test-{}-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos(),
            NEXT_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn save_preserves_original_backup_and_rejects_external_changes() {
    let fixture = Fixture::new();
    let root = fixture.0.join("project");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("main.rs"), "first\r\n").unwrap();
    let original = read(&root, Path::new("main.rs")).unwrap();
    let saved = save_with_home(&root, &original, "second\r\n", &fixture.0.join("home")).unwrap();
    assert_eq!(saved.text, "second\r\n");
    let backups = fs::read_dir(fixture.0.join("home/editor-backups"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let backup = fs::read_dir(backups)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read_to_string(backup).unwrap(), "first\r\n");
    fs::write(root.join("main.rs"), "external").unwrap();
    assert!(save_with_home(&root, &saved, "overwrite", &fixture.0.join("home")).is_err());
    assert_eq!(
        fs::read_to_string(root.join("main.rs")).unwrap(),
        "external"
    );
}

#[test]
fn hidden_and_environment_files_are_listed_and_environment_saves_keep_a_private_backup() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join(".env"), "fixture only").unwrap();
    fs::write(fixture.0.join(".hidden"), "x").unwrap();
    fs::create_dir(fixture.0.join(".git")).unwrap();
    fs::create_dir(fixture.0.join("node_modules")).unwrap();
    fs::write(fixture.0.join("binary"), [0, 1, 2]).unwrap();
    assert!(read(&fixture.0, Path::new("../outside")).is_err());
    assert!(read(&fixture.0, Path::new("binary")).is_err());
    let names: Vec<_> = list(&fixture.0, Path::new(""))
        .unwrap()
        .into_iter()
        .map(|e| e.relative)
        .collect();
    for expected in [".env", ".hidden", ".git", "node_modules"] {
        assert!(names.iter().any(|n| n == Path::new(expected)), "{expected}");
    }
    let document = read(&fixture.0, Path::new(".env")).unwrap();
    assert_eq!(document.text, "fixture only");
    let home = fixture.0.join("home");
    save_with_home(&fixture.0, &document, "changed", &home).unwrap();
    assert_eq!(
        fs::read_to_string(fixture.0.join(".env")).unwrap(),
        "changed"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = fs::read_dir(home.join("editor-backups"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        let backup = fs::read_dir(dir.path()).unwrap().next().unwrap().unwrap();
        assert_eq!(backup.metadata().unwrap().permissions().mode() & 0o077, 0);
    }
}

#[test]
fn editor_rejects_links_when_the_platform_can_create_them() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("target"), "content").unwrap();
    #[cfg(windows)]
    let linked =
        std::os::windows::fs::symlink_file(fixture.0.join("target"), fixture.0.join("link"));
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(fixture.0.join("target"), fixture.0.join("link"));
    if let Err(error) = linked {
        assert_eq!(error.raw_os_error(), Some(1314));
        return;
    }
    assert!(read(&fixture.0, Path::new("link")).is_err());
}

#[test]
fn oversized_folders_are_cut_to_the_limit_after_sorting() {
    let fixture = Fixture::new();
    for i in 0..LIST_LIMIT + 5 {
        fs::write(fixture.0.join(format!("f{i:05}")), "x").unwrap();
    }
    fs::create_dir(fixture.0.join("zdir")).unwrap();
    let entries = list(&fixture.0, Path::new("")).unwrap();
    assert_eq!(entries.len(), LIST_LIMIT);
    assert!(entries[0].directory);
}
