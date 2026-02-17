use anyhow::Result;
use eframe::egui;
use resvg::{tiny_skia, usvg};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::apps::{launch_app, search_apps, AppEntry};
use crate::calc;
use crate::config::Config;
use crate::web;

const BG_COLOR: egui::Color32 = egui::Color32::from_rgb(30, 30, 30);
const INPUT_BG: egui::Color32 = egui::Color32::from_rgb(50, 50, 50);
const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(230, 230, 230);
const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(140, 140, 140);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(99, 102, 241);
const SELECTED_BG: egui::Color32 = egui::Color32::from_rgb(55, 55, 65);
const SEPARATOR_COLOR: egui::Color32 = egui::Color32::from_rgb(60, 60, 60);
const CALC_ACCENT: egui::Color32 = egui::Color32::from_rgb(129, 140, 248);
const GOOGLE_ACCENT: egui::Color32 = egui::Color32::from_rgb(88, 166, 255);
const BORDER_COLOR: egui::Color32 = egui::Color32::from_rgb(70, 70, 70);

pub fn run(config: Config, apps: Vec<AppEntry>) -> Result<()> {
    let width = config.window_width as f32;
    let height = 420.0;

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([width, height])
            .with_min_inner_size([width, height])
            .with_max_inner_size([width, height])
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top(),
        ..Default::default()
    };

    eframe::run_native(
        "Spotly",
        native_options,
        Box::new(move |cc| {
            configure_style(&cc.egui_ctx);
            Ok(Box::new(SpotlyApp::new(config, apps)))
        }),
    )
    .map_err(|err| anyhow::anyhow!(err.to_string()))
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.override_text_color = Some(TEXT_PRIMARY);
    style.visuals.panel_fill = egui::Color32::TRANSPARENT;
    style.visuals.window_fill = BG_COLOR;
    style.visuals.extreme_bg_color = INPUT_BG;

    style.visuals.widgets.noninteractive.bg_fill = BG_COLOR;
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
    style.visuals.widgets.inactive.bg_fill = INPUT_BG;
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
    style.visuals.widgets.hovered.bg_fill = SELECTED_BG;
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
    style.visuals.widgets.active.bg_fill = ACCENT;
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
    style.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.4);
    style.visuals.selection.stroke = egui::Stroke::new(0.0, egui::Color32::TRANSPARENT);
    style.visuals.window_corner_radius = egui::CornerRadius::same(12);

    style.spacing.item_spacing = egui::vec2(8.0, 2.0);
    ctx.set_style(style);
}

struct SpotlyApp {
    config: Config,
    apps: Vec<AppEntry>,
    icon_cache: HashMap<PathBuf, egui::TextureHandle>,
    failed_icons: HashSet<PathBuf>,
    query: String,
    selected: usize,
    prev_query: String,
    has_been_focused: bool,
}

impl SpotlyApp {
    fn new(config: Config, apps: Vec<AppEntry>) -> Self {
        Self {
            config,
            apps,
            icon_cache: HashMap::new(),
            failed_icons: HashSet::new(),
            query: String::new(),
            selected: 0,
            prev_query: String::new(),
            has_been_focused: false,
        }
    }

    fn icon_texture_for(
        &mut self,
        ctx: &egui::Context,
        icon_path: &Path,
    ) -> Option<egui::TextureId> {
        if self.failed_icons.contains(icon_path) {
            return None;
        }

        if !self.icon_cache.contains_key(icon_path) {
            match load_icon_texture(ctx, icon_path) {
                Some(texture) => {
                    self.icon_cache.insert(icon_path.to_path_buf(), texture);
                }
                None => {
                    self.failed_icons.insert(icon_path.to_path_buf());
                    return None;
                }
            }
        }

        self.icon_cache.get(icon_path).map(|t| t.id())
    }

    fn filtered_indices(&self) -> (Option<String>, Option<String>, Vec<usize>, bool) {
        let calc_result = calc::evaluate(&self.query);
        let google_query = if self.query.trim().is_empty() {
            None
        } else {
            Some(self.query.trim().to_string())
        };
        let apps: Vec<usize> = search_apps(&self.query, &self.apps, self.config.max_results)
            .into_iter()
            .filter_map(|entry| {
                self.apps
                    .iter()
                    .position(|a| a.name == entry.name && a.exec == entry.exec)
            })
            .collect();

        let query = self.query.trim().to_lowercase();
        let has_name_match = !query.is_empty()
            && apps
                .iter()
                .any(|&idx| self.apps[idx].name.to_lowercase().contains(&query));

        (calc_result, google_query, apps, has_name_match)
    }
}

impl eframe::App for SpotlyApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut close = false;

        // Close on Escape
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }

        // Close on focus loss (click outside window)
        // Only after we've received focus at least once, to avoid closing on startup
        let is_focused = ctx.input(|i| i.focused);
        if is_focused {
            self.has_been_focused = true;
        }
        if self.has_been_focused && !is_focused {
            close = true;
        }

        // Reset selection when query changes
        if self.query != self.prev_query {
            self.selected = 0;
            self.prev_query = self.query.clone();
        }

        // Outer frame: the whole window background with rounded corners and border
        let outer_frame = egui::Frame::new()
            .fill(BG_COLOR)
            .inner_margin(egui::Margin::same(0))
            .corner_radius(12u8)
            .stroke(egui::Stroke::new(1.0, BORDER_COLOR));

        egui::CentralPanel::default()
            .frame(outer_frame)
            .show(ctx, |ui| {
                // === Search bar ===
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);

                    // Magnifying glass icon text
                    ui.label(
                        egui::RichText::new("\u{1F50D}")
                            .size(15.0)
                            .color(TEXT_SECONDARY),
                    );

                    ui.add_space(4.0);

                    let response = ui.add_sized(
                        [ui.available_width() - 16.0, 26.0],
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text(
                                egui::RichText::new("Search apps or calculate...")
                                    .color(TEXT_SECONDARY)
                                    .size(16.0),
                            )
                            .font(egui::FontId::proportional(16.0))
                            .frame(false)
                            .text_color(TEXT_PRIMARY),
                    );
                    if !response.has_focus() {
                        response.request_focus();
                    }
                });
                ui.add_space(10.0);

                // Separator
                let sep_rect = egui::Rect::from_min_size(
                    egui::pos2(ui.max_rect().left(), ui.cursor().top()),
                    egui::vec2(ui.max_rect().width(), 1.0),
                );
                ui.painter().rect_filled(sep_rect, 0.0, SEPARATOR_COLOR);
                ui.advance_cursor_after_rect(sep_rect);

                ui.add_space(4.0);

                // === Results ===
                let (calc_result, google_query, app_indices, has_name_match) =
                    self.filtered_indices();
                let has_calc = calc_result.is_some();
                let has_google = google_query.is_some();
                let google_after_apps = has_name_match;
                let total_items = app_indices.len()
                    + if has_calc { 1 } else { 0 }
                    + if has_google { 1 } else { 0 };

                if self.selected >= total_items && total_items > 0 {
                    self.selected = total_items - 1;
                }

                // Keyboard navigation
                if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown))
                    && self.selected + 1 < total_items
                {
                    self.selected += 1;
                }
                if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) && self.selected > 0 {
                    self.selected -= 1;
                }
                // Tab cycles forward
                if ctx.input(|i| i.key_pressed(egui::Key::Tab)) && total_items > 0 {
                    self.selected = (self.selected + 1) % total_items;
                }

                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add_space(2.0);
                        let mut idx = 0usize;

                        // Calculator result row
                        if let Some(ref result) = calc_result {
                            let is_selected = idx == self.selected;
                            draw_calc_row(ui, result, is_selected);
                            idx += 1;
                        }

                        // Google result row (before apps when no app name matches)
                        if !google_after_apps {
                            if let Some(ref query) = google_query {
                                let is_selected = idx == self.selected;
                                draw_google_row(ui, query, is_selected);
                                idx += 1;
                            }
                        }

                        // App result rows
                        for &app_idx in &app_indices {
                            let app_icon_path = self.apps[app_idx].icon_path.clone();
                            let is_selected = idx == self.selected;
                            let icon_texture = app_icon_path
                                .as_deref()
                                .and_then(|path| self.icon_texture_for(ctx, path));
                            let app_name = &self.apps[app_idx].name;
                            draw_app_row(ui, app_name, icon_texture, is_selected);
                            idx += 1;
                        }

                        // Google result row (after apps when app name matches)
                        if google_after_apps {
                            if let Some(ref query) = google_query {
                                let is_selected = idx == self.selected;
                                draw_google_row(ui, query, is_selected);
                            }
                        }

                        // Empty state
                        if total_items == 0 && !self.query.is_empty() {
                            ui.add_space(40.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("No results found")
                                        .color(TEXT_SECONDARY)
                                        .size(14.0),
                                );
                            });
                        }
                    });

                // Handle Enter to launch
                if ctx.input(|i| i.key_pressed(egui::Key::Enter)) && total_items > 0 {
                    if has_calc && self.selected == 0 {
                        close = true;
                    } else {
                        let app_start = (if has_calc { 1 } else { 0 })
                            + if !google_after_apps && has_google {
                                1
                            } else {
                                0
                            };
                        let app_end = app_start + app_indices.len();
                        let google_index = if has_google {
                            if google_after_apps {
                                app_end
                            } else {
                                if has_calc {
                                    1
                                } else {
                                    0
                                }
                            }
                        } else {
                            usize::MAX
                        };

                        if has_google && self.selected == google_index {
                            if let Some(query) = google_query.as_deref() {
                                let _ = web::search_google(query);
                            }
                            close = true;
                        } else if self.selected >= app_start && self.selected < app_end {
                            let app_index = self.selected - app_start;
                            if let Some(&matched_index) = app_indices.get(app_index) {
                                let _ = launch_app(&self.apps[matched_index]);
                            }
                            close = true;
                        }
                    }
                }
            });

        if close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn draw_app_row(ui: &mut egui::Ui, name: &str, icon: Option<egui::TextureId>, selected: bool) {
    let desired_size = egui::vec2(ui.available_width(), 36.0);
    let (rect, _response) = ui.allocate_exact_size(desired_size, egui::Sense::hover());

    let row_rect = rect.shrink2(egui::vec2(6.0, 0.0));

    if selected {
        ui.painter()
            .rect_filled(row_rect, egui::CornerRadius::same(8), SELECTED_BG);
    }

    if let Some(texture) = icon {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(row_rect.left() + 16.0, row_rect.center().y),
            egui::vec2(18.0, 18.0),
        );
        ui.painter().image(
            texture,
            icon_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    } else {
        let icon_center = egui::pos2(row_rect.left() + 16.0, row_rect.center().y);
        ui.painter()
            .circle_filled(icon_center, 4.0, ACCENT.gamma_multiply(0.7));
    }

    // App name
    let text_pos = egui::pos2(row_rect.left() + 34.0, row_rect.center().y - 8.0);
    let text_color = if selected {
        TEXT_PRIMARY
    } else {
        TEXT_SECONDARY.gamma_multiply(1.4)
    };
    ui.painter().text(
        text_pos,
        egui::Align2::LEFT_TOP,
        name,
        egui::FontId::proportional(14.0),
        text_color,
    );
}

fn load_icon_texture(ctx: &egui::Context, icon_path: &Path) -> Option<egui::TextureHandle> {
    let bytes = std::fs::read(icon_path).ok()?;
    let image = if is_svg(icon_path) {
        load_svg_rgba(&bytes)?
    } else {
        image::load_from_memory(&bytes).ok()?.to_rgba8()
    };
    let size = [image.width() as usize, image.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture(
        format!("app-icon:{}", icon_path.display()),
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}

fn is_svg(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("svg"))
        .unwrap_or(false)
}

fn load_svg_rgba(bytes: &[u8]) -> Option<image::RgbaImage> {
    let options = usvg::Options::default();
    let tree = usvg::Tree::from_data(bytes, &options).ok()?;
    let size = tree.size().to_int_size();
    let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height())?;
    let mut pixmap_mut = pixmap.as_mut();
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap_mut);

    image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), pixmap.take())
}

fn draw_calc_row(ui: &mut egui::Ui, result: &str, selected: bool) {
    let desired_size = egui::vec2(ui.available_width(), 40.0);
    let (rect, _response) = ui.allocate_exact_size(desired_size, egui::Sense::hover());

    let row_rect = rect.shrink2(egui::vec2(6.0, 0.0));

    if selected {
        ui.painter()
            .rect_filled(row_rect, egui::CornerRadius::same(8), SELECTED_BG);
    }

    // Calc icon dot
    let icon_center = egui::pos2(row_rect.left() + 16.0, row_rect.center().y);
    ui.painter()
        .circle_filled(icon_center, 4.0, CALC_ACCENT.gamma_multiply(0.8));

    // Result text
    let text_pos = egui::pos2(row_rect.left() + 34.0, row_rect.center().y - 9.0);
    ui.painter().text(
        text_pos,
        egui::Align2::LEFT_TOP,
        format!("= {result}"),
        egui::FontId::proportional(16.0),
        CALC_ACCENT,
    );
}

fn draw_google_row(ui: &mut egui::Ui, query: &str, selected: bool) {
    let desired_size = egui::vec2(ui.available_width(), 40.0);
    let (rect, _response) = ui.allocate_exact_size(desired_size, egui::Sense::hover());

    let row_rect = rect.shrink2(egui::vec2(6.0, 0.0));

    if selected {
        ui.painter()
            .rect_filled(row_rect, egui::CornerRadius::same(8), SELECTED_BG);
    }

    let icon_center = egui::pos2(row_rect.left() + 16.0, row_rect.center().y);
    ui.painter()
        .circle_filled(icon_center, 4.0, GOOGLE_ACCENT.gamma_multiply(0.8));

    let label = format!("Search Google for \"{query}\"");
    let text_pos = egui::pos2(row_rect.left() + 34.0, row_rect.center().y - 8.0);
    let text_color = if selected {
        TEXT_PRIMARY
    } else {
        TEXT_SECONDARY.gamma_multiply(1.4)
    };
    ui.painter().text(
        text_pos,
        egui::Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(14.0),
        text_color,
    );
}
