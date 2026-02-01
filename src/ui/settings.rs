use nexus::imgui::{InputText, StyleVar, TreeNodeFlags, Ui};
use once_cell::sync::Lazy;
use parking_lot::Mutex;

use crate::config::{save_user_config, RUNTIME_CONFIG};

static URL_INPUT: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));

pub fn render_settings(ui: &Ui) {
    let _padding = ui.push_style_var(StyleVar::FramePadding([6.0, 4.0]));
    let _spacing = ui.push_style_var(StyleVar::ItemSpacing([8.0, 6.0]));

    // --- Markerpacks Location ---
    if ui.collapsing_header("Markerpacks Location", TreeNodeFlags::DEFAULT_OPEN) {
        ui.indent();
        ui.text_disabled("Folder where .taco marker packs are stored.");
        ui.spacing();

        let mut location = RUNTIME_CONFIG.lock().markerpacks_location.clone();

        ui.set_next_item_width(ui.content_region_avail()[0] - 80.0);
        InputText::new(ui, "##markerpacks_path", &mut location)
            .hint("Path to markerpacks folder")
            .read_only(true)
            .build();

        ui.same_line();
        if ui.button_with_size("Browse", [72.0, 0.0]) {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                RUNTIME_CONFIG.lock().markerpacks_location = folder.display().to_string();
                save_user_config();
            }
        }
        ui.unindent();
    }

    ui.spacing();
    ui.spacing();

    // --- Library URLs ---
    if ui.collapsing_header("Library URLs", TreeNodeFlags::DEFAULT_OPEN) {
        ui.indent();
        ui.text_disabled("JSON endpoints that list available marker packs.");
        ui.spacing();

        let mut url = URL_INPUT.lock().clone();

        ui.set_next_item_width(ui.content_region_avail()[0] - 52.0);
        InputText::new(ui, "##library_url", &mut url)
            .hint("https://example.com/library.json")
            .build();
        *URL_INPUT.lock() = url.clone();

        ui.same_line();
        if ui.button_with_size("Add", [44.0, 0.0]) && !url.trim().is_empty() {
            RUNTIME_CONFIG.lock().library_urls.push(url.trim().to_string());
            save_user_config();
            *URL_INPUT.lock() = String::new();
        }

        ui.spacing();

        let urls: Vec<String> = RUNTIME_CONFIG.lock().library_urls.clone();
        let mut to_remove: Option<usize> = None;

        if urls.is_empty() {
            ui.text_disabled("No library URLs configured.");
        } else {
            for (i, lib_url) in urls.iter().enumerate() {
                let _id = ui.push_id(i as i32);
                ui.bullet_text(lib_url);
                ui.same_line();
                if ui.small_button("Remove") {
                    to_remove = Some(i);
                }
            }
        }

        if let Some(idx) = to_remove {
            RUNTIME_CONFIG.lock().library_urls.remove(idx);
            save_user_config();
        }
        ui.unindent();
    }

    ui.spacing();
    ui.spacing();

    // --- Auto Update ---
    if ui.collapsing_header("Auto Update", TreeNodeFlags::DEFAULT_OPEN) {
        ui.indent();
        let mut auto_update = RUNTIME_CONFIG.lock().auto_update;
        if ui.checkbox("Check for updates on addon load", &mut auto_update) {
            RUNTIME_CONFIG.lock().auto_update = auto_update;
            save_user_config();
        }
        ui.text_disabled("Automatically downloads updates for installed packs.");
        ui.unindent();
    }
}
