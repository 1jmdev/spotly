use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use directories::{BaseDirs, UserDirs};

#[derive(Debug, Clone)]
pub struct AppEntry {
    pub name: String,
    pub exec: String,
}

pub fn load_apps() -> Vec<AppEntry> {
    let mut apps = Vec::new();
    for dir in app_dirs() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                    continue;
                }
                if let Some(app) = parse_desktop_entry(&path) {
                    apps.push(app);
                }
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps.dedup_by(|a, b| a.name == b.name && a.exec == b.exec);
    apps
}

pub fn search_apps<'a>(query: &str, apps: &'a [AppEntry], limit: usize) -> Vec<&'a AppEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return apps.iter().take(limit).collect();
    }

    let mut scored: Vec<(&AppEntry, i32)> = apps
        .iter()
        .filter_map(|app| {
            let name = app.name.to_lowercase();
            let score = score_match(&q, &name)?;
            Some((app, score))
        })
        .collect();

    scored.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.name.cmp(&b.0.name)));
    scored.into_iter().take(limit).map(|(app, _)| app).collect()
}

pub fn launch_app(app: &AppEntry) -> anyhow::Result<()> {
    Command::new("sh").arg("-c").arg(&app.exec).spawn()?;
    Ok(())
}

fn app_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/usr/share/applications")];

    if let Some(base) = BaseDirs::new() {
        dirs.push(base.home_dir().join(".local/share/applications"));
    }
    if let Some(user) = UserDirs::new() {
        dirs.push(
            user.home_dir()
                .join(".local/share/flatpak/exports/share/applications"),
        );
    }

    dirs
}

fn parse_desktop_entry(path: &Path) -> Option<AppEntry> {
    let content = fs::read_to_string(path).ok()?;
    let mut in_desktop = false;
    let mut name = None;
    let mut exec = None;
    let mut no_display = false;
    let mut categories = String::new();
    let mut only_show_in = None::<String>;

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            in_desktop = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop {
            continue;
        }

        if let Some((k, v)) = line.split_once('=') {
            match k {
                "Name" => name = Some(v.trim().to_string()),
                "Exec" => exec = Some(clean_exec(v.trim())),
                "NoDisplay" | "Hidden" => {
                    if v.trim().eq_ignore_ascii_case("true") {
                        no_display = true;
                    }
                }
                "Type" if v.trim() != "Application" => return None,
                "Categories" => categories = v.trim().to_lowercase(),
                "OnlyShowIn" => only_show_in = Some(v.trim().to_string()),
                _ => {}
            }
        }
    }

    if no_display {
        return None;
    }

    let name = name?;
    let exec = exec?;
    if name.is_empty() || exec.is_empty() {
        return None;
    }

    // Filter out non-user-facing apps
    if is_junk_app(&name, &exec, &categories, &only_show_in) {
        return None;
    }

    Some(AppEntry { name, exec })
}

fn is_junk_app(name: &str, _exec: &str, categories: &str, only_show_in: &Option<String>) -> bool {
    let lower = name.to_lowercase();

    // Filter known non-user-facing categories
    let junk_categories = ["documentation", "x-kde-more", "konsole"];
    for cat in &junk_categories {
        if categories.contains(cat) {
            return true;
        }
    }

    // Filter known system/dev tools that clutter the launcher
    let junk_prefixes = [
        "avahi", "bssh", "bvnc", "cmake", "qv4l2", "qvidcap", "electron", "lstopo",
    ];
    for prefix in &junk_prefixes {
        if lower.starts_with(prefix) {
            return true;
        }
    }

    // Filter desktop-specific entries that won't work outside their DE
    if let Some(show_in) = only_show_in {
        let envs: Vec<&str> = show_in.split(';').map(str::trim).collect();
        let current_desktop = std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .to_lowercase();
        if !envs
            .iter()
            .any(|e| current_desktop.contains(&e.to_lowercase()))
        {
            return true;
        }
    }

    false
}

fn clean_exec(exec: &str) -> String {
    let mut out = String::with_capacity(exec.len());
    let mut chars = exec.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '%' {
            let _ = chars.next();
            continue;
        }
        out.push(ch);
    }

    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn score_match(query: &str, name: &str) -> Option<i32> {
    if name == query {
        return Some(1000);
    }
    if let Some(pos) = name.find(query) {
        return Some(800 - pos as i32);
    }

    let mut qi = 0;
    for ch in name.chars() {
        if qi < query.len() && ch == query.as_bytes()[qi] as char {
            qi += 1;
        }
    }
    if qi == query.len() {
        return Some(300 - name.len() as i32);
    }

    None
}
