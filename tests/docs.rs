//! The version in Cargo.toml must appear everywhere the documents name the
//! current release, so a release cannot ship with a guide that still names
//! the one before.

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn read(file: &str) -> String {
    let path = format!("{}/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
        .replace("\r\n", "\n")
}

/// Work already in the documents but not released yet sits under a heading
/// like this, above the newest release.
fn is_unreleased(line: &str) -> bool {
    line.contains("not released yet") || line.contains("ยังไม่ปล่อย")
}

/// The first `###` heading of the version history, the newest release.
fn newest_history_heading(guide: &str) -> String {
    let history = guide
        .split_once("\n## 9.")
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| panic!("no section 9 (version history)"));
    history
        .lines()
        .find(|l| l.starts_with("### ") && !is_unreleased(l))
        .unwrap_or_else(|| panic!("section 9 has no ### heading"))
        .to_string()
}

/// The first bold line of the "what's new" section, the newest release.
fn newest_whats_new(readme: &str, heading: &str) -> String {
    let section = readme
        .split_once(heading)
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| panic!("no {heading} section"));
    section
        .lines()
        .find(|l| l.starts_with("**") && !is_unreleased(l))
        .unwrap_or_else(|| panic!("{heading} has no bold line"))
        .to_string()
}

#[test]
fn guides_name_the_current_version_at_the_top() {
    for (file, words) in [
        ("GUIDE.md", format!("`thai-tidy` {VERSION}:")),
        ("GUIDE.th.md", format!("รุ่น {VERSION} ")),
    ] {
        let guide = read(file);
        let top: String = guide.lines().take(8).collect::<Vec<_>>().join("\n");
        assert!(
            top.contains(&words),
            "{file} does not name {VERSION} near the top:\n{top}"
        );
    }
}

#[test]
fn version_history_starts_with_the_current_version() {
    for file in ["GUIDE.md", "GUIDE.th.md"] {
        let heading = newest_history_heading(&read(file));
        assert!(
            heading.starts_with(&format!("### {VERSION} (")),
            "{file}: newest history entry is {heading:?}, Cargo.toml says {VERSION}"
        );
    }
}

#[test]
fn whats_new_starts_with_the_current_version() {
    for (file, heading) in [
        ("README.md", "## What's new"),
        ("README.th.md", "## รุ่นนี้มีอะไรใหม่"),
    ] {
        let line = newest_whats_new(&read(file), heading);
        assert_eq!(
            line,
            format!("**{VERSION}**"),
            "{file}: what's new starts with {line:?}, Cargo.toml says {VERSION}"
        );
    }
}
