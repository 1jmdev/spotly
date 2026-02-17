use anyhow::{Context, Result, bail};
use std::process::Command;

pub fn search_google(query: &str) -> Result<()> {
    let url = google_search_url(query).context("search query is empty")?;
    let browser = open_in_default_browser(&url)?;
    focus_browser_window(browser)
}

pub fn google_search_url(query: &str) -> Option<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }

    let encoded = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect::<String>();
    Some(format!("https://www.google.com/search?q={encoded}"))
}

fn open_in_default_browser(url: &str) -> Result<Option<&'static str>> {
    if try_open_default(url).is_ok() {
        return Ok(None);
    }

    for (program, args, browser_name) in fallback_browser_commands(url) {
        if run_open_command(program, &args).is_ok() {
            return Ok(browser_name);
        }
    }

    bail!("failed to open browser for URL")
}

fn focus_browser_window(browser_name: Option<&'static str>) -> Result<()> {
    if cfg!(target_os = "macos") {
        return focus_macos_browser(browser_name);
    }

    Ok(())
}

#[cfg(target_os = "macos")]
fn focus_macos_browser(browser_name: Option<&'static str>) -> Result<()> {
    if let Some(name) = browser_name {
        let script = format!("tell application \"{name}\" to activate");
        run_open_command("osascript", &["-e", &script])?;
        return Ok(());
    }

    let output = Command::new("osascript")
        .args(["-e", "id of application (path to default web browser)"])
        .output()
        .context("failed to resolve default browser on macOS")?;
    if !output.status.success() {
        bail!("failed to resolve default browser on macOS")
    }

    let bundle_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if bundle_id.is_empty() {
        bail!("resolved empty default browser bundle id")
    }

    let script = format!("tell application id \"{bundle_id}\" to activate");
    run_open_command("osascript", &["-e", &script])
}

#[cfg(not(target_os = "macos"))]
fn focus_macos_browser(_browser_name: Option<&'static str>) -> Result<()> {
    Ok(())
}

fn try_open_default(url: &str) -> Result<()> {
    if cfg!(target_os = "macos") {
        run_open_command("open", &[url])
    } else if cfg!(target_os = "windows") {
        run_open_command("cmd", &["/C", "start", "", url])
    } else {
        if try_open_default_linux_browser(url).is_ok() {
            Ok(())
        } else if run_open_command("gio", &["open", url]).is_ok() {
            Ok(())
        } else {
            run_open_command("xdg-open", &[url])
        }
    }
}

#[cfg(target_os = "linux")]
fn try_open_default_linux_browser(url: &str) -> Result<()> {
    if let Some(desktop_file) = default_browser_desktop_file() {
        if let Some(app_id) = desktop_file.strip_suffix(".desktop") {
            if run_open_command("gtk-launch", &[app_id, url]).is_ok() {
                return Ok(());
            }
        }
        if run_open_command("gtk-launch", &[&desktop_file, url]).is_ok() {
            return Ok(());
        }
    }

    bail!("failed to launch default browser desktop app")
}

#[cfg(not(target_os = "linux"))]
fn try_open_default_linux_browser(_url: &str) -> Result<()> {
    bail!("linux browser resolution unsupported on this platform")
}

#[cfg(target_os = "linux")]
fn default_browser_desktop_file() -> Option<String> {
    let output = Command::new("xdg-settings")
        .args(["get", "default-web-browser"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }

    let desktop = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if desktop.is_empty() {
        None
    } else {
        Some(desktop)
    }
}

fn fallback_browser_commands(url: &str) -> Vec<(&'static str, Vec<&str>, Option<&'static str>)> {
    if cfg!(target_os = "macos") {
        vec![
            (
                "open",
                vec!["-a", "Google Chrome", url],
                Some("Google Chrome"),
            ),
            ("open", vec!["-a", "Safari", url], Some("Safari")),
            ("open", vec!["-a", "Firefox", url], Some("Firefox")),
            (
                "open",
                vec!["-a", "Brave Browser", url],
                Some("Brave Browser"),
            ),
            (
                "open",
                vec!["-a", "Microsoft Edge", url],
                Some("Microsoft Edge"),
            ),
        ]
    } else if cfg!(target_os = "windows") {
        vec![
            ("chrome", vec![url], Some("Google Chrome")),
            ("msedge", vec![url], Some("Microsoft Edge")),
            ("firefox", vec![url], Some("Firefox")),
        ]
    } else {
        vec![
            ("google-chrome", vec![url], Some("Google Chrome")),
            ("chromium", vec![url], Some("Chromium")),
            ("firefox", vec![url], Some("Firefox")),
            ("brave-browser", vec![url], Some("Brave Browser")),
            ("opera", vec![url], Some("Opera")),
        ]
    }
}

fn run_open_command(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to start {program}"))?;

    if status.success() {
        Ok(())
    } else {
        bail!("{program} exited with status {status}")
    }
}

#[cfg(test)]
mod tests {
    use super::google_search_url;

    #[test]
    fn encodes_google_query() {
        let url = google_search_url("rust lifetimes & borrowing").unwrap();
        assert_eq!(
            url,
            "https://www.google.com/search?q=rust+lifetimes+%26+borrowing"
        );
    }

    #[test]
    fn returns_none_for_blank_query() {
        assert_eq!(google_search_url("   "), None);
    }
}
