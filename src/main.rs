mod apps;
mod calc;
mod config;
mod hotkey;
mod ipc;
mod ui;
mod web;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process::{Child, Command as ProcessCommand, Stdio};
use std::thread;
use std::time::Duration;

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
        Command::Toggle => toggle(),
        Command::Daemon => run_daemon(),
        Command::Ui => run_ui(),
    }
}

fn toggle() -> Result<()> {
    if ipc::send_message("toggle").is_ok() {
        return Ok(());
    }

    let exe = std::env::current_exe()?;
    ProcessCommand::new(exe)
        .arg("daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    for _ in 0..8 {
        thread::sleep(Duration::from_millis(60));
        if ipc::send_message("toggle").is_ok() {
            return Ok(());
        }
    }

    anyhow::bail!("failed to talk to spotly daemon")
}

fn run_daemon() -> Result<()> {
    let listener = ipc::bind_listener()?;
    let mut child: Option<Child> = None;

    for stream in listener.incoming() {
        let stream = match stream {
            Ok(stream) => stream,
            Err(_) => continue,
        };

        let message = ipc::read_message(stream)?;
        if message == "toggle" {
            cleanup_child(&mut child);
            if child.is_some() {
                kill_child(&mut child);
            } else {
                child = Some(spawn_ui()?);
            }
        }
    }

    Ok(())
}

fn run_ui() -> Result<()> {
    let cfg = Config::load_or_create()?;
    let apps = apps::load_apps();
    ui::run(cfg, apps)
}

fn spawn_ui() -> Result<Child> {
    let exe = std::env::current_exe()?;
    let child = ProcessCommand::new(exe).arg("ui").spawn()?;
    Ok(child)
}

fn cleanup_child(child: &mut Option<Child>) {
    if let Some(process) = child.as_mut() {
        if process.try_wait().ok().flatten().is_some() {
            *child = None;
        }
    }
}

fn kill_child(child: &mut Option<Child>) {
    if let Some(mut process) = child.take() {
        let _ = process.kill();
        let _ = process.wait();
    }
}

fn print_bind() -> Result<()> {
    let cfg = Config::load_or_create()?;
    let exe = std::env::current_exe()?;
    let exe_str = exe.display().to_string();
    let hotkey = hotkey::Hotkey::parse(&cfg.hotkey)?;

    println!("Configured hotkey: {}", cfg.hotkey);
    println!();
    println!("Hyprland:");
    println!("{}", hotkey.hyprland_bind(&exe_str));
    println!();
    println!("Sway:");
    println!("{}", hotkey.sway_bind(&exe_str));

    Ok(())
}
