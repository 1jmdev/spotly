use anyhow::{Context, Result, bail};
use std::process::Command;

pub fn search_google(query: &str) -> Result<()> {
    let url = google_search_url(query).context("search query is empty")?;
    open_in_default_browser(&url)
}

pub fn google_search_url(query: &str) -> Option<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }

    let encoded = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect::<String>();
    Some(format!("https://www.google.com/search?q={encoded}"))
}

fn open_in_default_browser(url: &str) -> Result<()> {
    if try_open_default(url).is_ok() {
        return Ok(());
    }

    for (program, args) in fallback_browser_commands(url) {
        if run_open_command(program, &args).is_ok() {
            return Ok(());
        }
    }

    bail!("failed to open browser for URL")
}

fn try_open_default(url: &str) -> Result<()> {
    if cfg!(target_os = "macos") {
        run_open_command("open", &[url])
    } else if cfg!(target_os = "windows") {
        run_open_command("cmd", &["/C", "start", "", url])
    } else {
        run_open_command("xdg-open", &[url])
    }
}

fn fallback_browser_commands(url: &str) -> Vec<(&'static str, Vec<&str>)> {
    if cfg!(target_os = "macos") {
        vec![
            ("open", vec!["-a", "Google Chrome", url]),
            ("open", vec!["-a", "Safari", url]),
            ("open", vec!["-a", "Firefox", url]),
            ("open", vec!["-a", "Brave Browser", url]),
            ("open", vec!["-a", "Microsoft Edge", url]),
        ]
    } else if cfg!(target_os = "windows") {
        vec![
            ("chrome", vec![url]),
            ("msedge", vec![url]),
            ("firefox", vec![url]),
        ]
    } else {
        vec![
            ("google-chrome", vec![url]),
            ("chromium", vec![url]),
            ("firefox", vec![url]),
            ("brave-browser", vec![url]),
            ("opera", vec![url]),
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
