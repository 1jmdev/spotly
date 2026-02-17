mod apps;
mod calc;
mod config;
mod ui;

use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::config::Config;

#[derive(Parser, Debug)]
#[command(name = "spotly", version, about = "Lightweight spotlight alternative")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    PrintBind,
    Toggle,
    Daemon,
    Ui,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Command::Ui) {
        Command::PrintBind => print_bind(),
        Command::Toggle => {
            println!("toggle not implemented yet");
            Ok(())
        }
        Command::Daemon => {
            println!("daemon not implemented yet");
            Ok(())
        }
        Command::Ui => run_ui(),
    }
}

fn run_ui() -> Result<()> {
    let cfg = Config::load_or_create()?;
    let apps = apps::load_apps();
    ui::run(cfg, apps)
}

fn print_bind() -> Result<()> {
    let cfg = Config::load_or_create()?;
    let exe = std::env::current_exe()?;

    println!("Configured hotkey: {}", cfg.hotkey);
    println!();
    println!("Hyprland:");
    println!("bind = ALT, SPACE, exec, {} toggle", exe.display());
    println!();
    println!("Sway:");
    println!("bindsym Mod1+space exec {} toggle", exe.display());

    Ok(())
}
