use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct Hotkey {
    modifiers: Vec<String>,
    key: String,
}

impl Hotkey {
    pub fn parse(input: &str) -> Result<Self> {
        let parts: Vec<String> = input
            .split('+')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(|v| v.to_string())
            .collect();

        if parts.len() < 2 {
            bail!("hotkey must contain at least one modifier and one key")
        }

        let key = parts.last().cloned().unwrap_or_default();
        let modifiers = parts[..parts.len() - 1].to_vec();

        Ok(Self { modifiers, key })
    }

    pub fn hyprland_bind(&self, executable: &str) -> String {
        let mods = self
            .modifiers
            .iter()
            .map(|m| map_hypr_modifier(m))
            .collect::<Vec<_>>()
            .join(" ");

        format!(
            "bind = {}, {}, exec, {} toggle",
            mods,
            self.key.to_uppercase(),
            executable
        )
    }

    pub fn sway_bind(&self, executable: &str) -> String {
        let mods = self
            .modifiers
            .iter()
            .map(|m| map_sway_modifier(m))
            .collect::<Vec<_>>()
            .join("+");

        format!(
            "bindsym {}+{} exec {} toggle",
            mods,
            self.key.to_lowercase(),
            executable
        )
    }
}

fn map_hypr_modifier(modifier: &str) -> String {
    match modifier.to_lowercase().as_str() {
        "alt" => "ALT".to_string(),
        "ctrl" | "control" => "CTRL".to_string(),
        "super" | "meta" | "win" => "SUPER".to_string(),
        "shift" => "SHIFT".to_string(),
        other => other.to_uppercase(),
    }
}

fn map_sway_modifier(modifier: &str) -> String {
    match modifier.to_lowercase().as_str() {
        "alt" => "Mod1".to_string(),
        "ctrl" | "control" => "Ctrl".to_string(),
        "super" | "meta" | "win" => "Mod4".to_string(),
        "shift" => "Shift".to_string(),
        other => other.to_string(),
    }
}
