use anyhow::Result;
use eframe::egui;

use crate::apps::{launch_app, search_apps, AppEntry};
use crate::calc;
use crate::config::Config;

pub fn run(config: Config, apps: Vec<AppEntry>) -> Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([config.window_width as f32, 320.0])
            .with_resizable(false)
            .with_title("Spotly"),
        ..Default::default()
    };

    eframe::run_native(
        "Spotly",
        native_options,
        Box::new(move |_cc| Ok(Box::new(SpotlyApp::new(config, apps)))),
    )
    .map_err(|err| anyhow::anyhow!(err.to_string()))
}

struct SpotlyApp {
    config: Config,
    apps: Vec<AppEntry>,
    query: String,
    selected: usize,
}

impl SpotlyApp {
    fn new(config: Config, apps: Vec<AppEntry>) -> Self {
        Self {
            config,
            apps,
            query: String::new(),
            selected: 0,
        }
    }

    fn filtered_indices(&self) -> (Option<String>, Vec<usize>) {
        let calc_result = calc::evaluate(&self.query);
        let apps = search_apps(&self.query, &self.apps, self.config.max_results)
            .into_iter()
            .filter_map(|entry| {
                self.apps
                    .iter()
                    .position(|a| a.name == entry.name && a.exec == entry.exec)
            })
            .collect();
        (calc_result, apps)
    }
}

impl eframe::App for SpotlyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut close = false;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(6.0);
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search apps or type a calculation")
                    .desired_width(f32::INFINITY),
            );
            if !response.has_focus() {
                response.request_focus();
            }

            let (calc_result, apps) = self.filtered_indices();
            let mut total_items = apps.len();
            if calc_result.is_some() {
                total_items += 1;
            }
            if self.selected >= total_items && total_items > 0 {
                self.selected = total_items - 1;
            }

            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) && self.selected + 1 < total_items
            {
                self.selected += 1;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) && self.selected > 0 {
                self.selected -= 1;
            }

            ui.add_space(8.0);

            let mut idx = 0usize;
            if let Some(result) = calc_result {
                let selected = idx == self.selected;
                let prefix = if selected { ">" } else { " " };
                ui.label(format!("{prefix} = {result}"));
                idx += 1;
            }

            for app_index in apps {
                let app = &self.apps[app_index];
                let selected = idx == self.selected;
                let prefix = if selected { ">" } else { " " };
                ui.label(format!("{prefix} {}", app.name));
                idx += 1;
            }

            if total_items == 0 {
                ui.label("No matches");
            }

            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                let offset = if calc::evaluate(&self.query).is_some() {
                    1
                } else {
                    0
                };
                if self.selected >= offset {
                    let app_index = self.selected - offset;
                    let (_, matches) = self.filtered_indices();
                    if let Some(matched_index) = matches.get(app_index) {
                        let _ = launch_app(&self.apps[*matched_index]);
                    }
                }
                close = true;
            }
        });

        if close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
