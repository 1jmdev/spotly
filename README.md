# spotly

Fast spotlight-like launcher for Linux with Wayland-friendly hotkey setup.

## Features

- Alt+Space style launcher via compositor keybind + `spotly toggle`
- App search from `.desktop` entries
- Inline calculator (`2+2`, `=12/3`, `(5+7)*2`)
- Config file at `~/.config/spotly/config`

## Build

```bash
cargo build --release
```

## Run

Start daemon manually:

```bash
./target/release/spotly daemon
```

Toggle launcher:

```bash
./target/release/spotly toggle
```

## Config

On first run, Spotly creates:

`~/.config/spotly/config`

Example:

```toml
hotkey = "Alt+Space"
max_results = 8
window_width = 720
window_position = "top-center"
```

## Keybind output

Generate compositor-ready bindings from config:

```bash
./target/release/spotly print-bind
```

Then paste the output in your compositor config.
