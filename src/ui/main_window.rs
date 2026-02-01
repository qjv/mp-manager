use nexus::imgui::{Condition, InputText, StyleColor, StyleVar, Ui, Window};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::cmp::Ordering;

use crate::config::RUNTIME_CONFIG;
use crate::data::{DownloadStatus, FetchStatus, MarkerPackEntry, PackStatus, LIBRARY};
use crate::fetch;
use crate::manager;

static SEARCH_TEXT: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));

#[derive(Clone, Copy, PartialEq)]
enum SortColumn {
    Name,
    Author,
    Size,
    Updated,
}

#[derive(Clone, Copy, PartialEq)]
enum SortDir {
    Asc,
    Desc,
}

static SORT_COL: Lazy<Mutex<SortColumn>> = Lazy::new(|| Mutex::new(SortColumn::Name));
static SORT_DIR: Lazy<Mutex<SortDir>> = Lazy::new(|| Mutex::new(SortDir::Asc));

enum PendingAction {
    Download { url: String, file_name: String },
    Update { url: String, file_name: String },
    Delete { file_name: String },
    Refresh,
}

struct FrameSnapshot {
    packs: Vec<MarkerPackEntry>,
    fetch_status: FetchStatus,
    downloads: std::collections::HashMap<String, DownloadStatus>,
}

fn sort_header(ui: &Ui, label: &str, col: SortColumn) {
    let current_col = *SORT_COL.lock();
    let current_dir = *SORT_DIR.lock();

    let display = if current_col == col {
        match current_dir {
            SortDir::Asc => format!("{} ^", label),
            SortDir::Desc => format!("{} v", label),
        }
    } else {
        label.to_string()
    };

    if ui.small_button(&display) {
        if current_col == col {
            *SORT_DIR.lock() = match current_dir {
                SortDir::Asc => SortDir::Desc,
                SortDir::Desc => SortDir::Asc,
            };
        } else {
            *SORT_COL.lock() = col;
            *SORT_DIR.lock() = SortDir::Asc;
        }
    }
}

fn apply_sort(packs: &mut [MarkerPackEntry]) {
    let col = *SORT_COL.lock();
    let dir = *SORT_DIR.lock();

    packs.sort_by(|a, b| {
        let cmp = match col {
            SortColumn::Name => a.remote.name.to_lowercase().cmp(&b.remote.name.to_lowercase()),
            SortColumn::Author => a
                .remote
                .author_name
                .to_lowercase()
                .cmp(&b.remote.author_name.to_lowercase()),
            SortColumn::Size => a
                .remote
                .size
                .partial_cmp(&b.remote.size)
                .unwrap_or(Ordering::Equal),
            SortColumn::Updated => a.remote.last_update.cmp(&b.remote.last_update),
        };
        match dir {
            SortDir::Asc => cmp,
            SortDir::Desc => cmp.reverse(),
        }
    });
}

fn matches_search(entry: &MarkerPackEntry, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let r = &entry.remote;
    r.name.to_lowercase().contains(query)
        || r.author_name.to_lowercase().contains(query)
        || r.description.to_lowercase().contains(query)
        || r.categories.to_lowercase().contains(query)
        || r.file_name.to_lowercase().contains(query)
        || r.info.to_lowercase().contains(query)
        || r.author_username.to_lowercase().contains(query)
}

const GREEN: [f32; 4] = [0.4, 0.9, 0.4, 1.0];
const RED: [f32; 4] = [1.0, 0.3, 0.3, 1.0];
const ORANGE: [f32; 4] = [1.0, 0.7, 0.2, 1.0];

pub fn render_main_window(ui: &Ui) {
    let show = {
        let config = RUNTIME_CONFIG.lock();
        config.show_main_window
    };
    if !show {
        return;
    }

    let mut open = true;
    let mut pending_action: Option<PendingAction> = None;

    Window::new("Markerpack Manager")
        .size([700.0, 500.0], Condition::FirstUseEver)
        .opened(&mut open)
        .build(ui, || {
            let _pad = ui.push_style_var(StyleVar::ItemSpacing([6.0, 4.0]));

            // --- Toolbar ---
            if ui.button("Refresh") {
                pending_action = Some(PendingAction::Refresh);
            }

            ui.same_line();

            let mut search = SEARCH_TEXT.lock().clone();
            ui.set_next_item_width(ui.content_region_avail()[0] - 80.0);
            InputText::new(ui, "##search", &mut search)
                .hint("Search packs...")
                .build();
            *SEARCH_TEXT.lock() = search.clone();

            // Snapshot and sort
            let mut snap = {
                let lib = LIBRARY.lock();
                FrameSnapshot {
                    packs: lib.packs.clone(),
                    fetch_status: lib.fetch_status.clone(),
                    downloads: lib.active_downloads.clone(),
                }
            };
            apply_sort(&mut snap.packs);

            ui.same_line();
            ui.text_disabled(format!("{}", snap.packs.len()));

            if let FetchStatus::Fetching = &snap.fetch_status {
                ui.same_line();
                ui.text_disabled("Fetching...");
            }
            if let FetchStatus::Error(ref err) = snap.fetch_status {
                ui.same_line();
                ui.text_colored(RED, "Error");
                if ui.is_item_hovered() {
                    ui.tooltip(|| ui.text_wrapped(err));
                }
            }

            ui.separator();

            // --- Header row ---
            ui.columns(5, "##pack_columns", true);
            sort_header(ui, "Name", SortColumn::Name);
            ui.next_column();
            sort_header(ui, "Author", SortColumn::Author);
            ui.next_column();
            sort_header(ui, "Size", SortColumn::Size);
            ui.next_column();
            sort_header(ui, "Updated", SortColumn::Updated);
            ui.next_column();
            ui.text("Actions");
            ui.next_column();
            ui.separator();

            // --- Pack rows ---
            let search_lower = search.to_lowercase();

            for (i, entry) in snap.packs.iter().enumerate() {
                if !matches_search(entry, &search_lower) {
                    continue;
                }

                let _id = ui.push_id(i as i32);

                let is_installed = entry.status == PackStatus::Installed;
                let is_update = entry.status == PackStatus::UpdateAvailable;
                let row_color = if is_installed {
                    Some(ui.push_style_color(StyleColor::Text, GREEN))
                } else if is_update {
                    Some(ui.push_style_color(StyleColor::Text, ORANGE))
                } else {
                    None
                };

                // Name
                ui.text(&entry.remote.name);
                if ui.is_item_hovered() && !entry.remote.description.is_empty() {
                    // Drop row color so tooltip renders in default color
                    drop(row_color);
                    ui.tooltip(|| {
                        ui.push_text_wrap_pos_with_pos(400.0);
                        ui.text_wrapped(&entry.remote.description);
                    });

                    // Skip the rest since we consumed row_color
                    ui.next_column();
                    ui.text(&entry.remote.author_name);
                    ui.next_column();
                    if entry.remote.size > 0.0 {
                        ui.text(format!("{:.1} MB", entry.remote.size));
                    } else {
                        ui.text("-");
                    }
                    ui.next_column();
                    ui.text(
                        entry
                            .remote
                            .last_update
                            .get(..10)
                            .unwrap_or(&entry.remote.last_update),
                    );
                    ui.next_column();
                    render_actions(ui, entry, &snap.downloads, &mut pending_action);
                    ui.next_column();
                    continue;
                }
                ui.next_column();

                // Author
                ui.text(&entry.remote.author_name);
                ui.next_column();

                // Size
                if entry.remote.size > 0.0 {
                    ui.text(format!("{:.1} MB", entry.remote.size));
                } else {
                    ui.text("-");
                }
                ui.next_column();

                // Updated
                ui.text(
                    entry
                        .remote
                        .last_update
                        .get(..10)
                        .unwrap_or(&entry.remote.last_update),
                );
                ui.next_column();

                drop(row_color);

                // Actions (no row tint)
                render_actions(ui, entry, &snap.downloads, &mut pending_action);
                ui.next_column();
            }

            ui.columns(1, "##end_columns", false);

            // --- Execute deferred action (no locks held) ---
            if let Some(action) = pending_action {
                match action {
                    PendingAction::Download { url, file_name } => {
                        manager::download_pack(&url, &file_name);
                    }
                    PendingAction::Update { url, file_name } => {
                        manager::update_pack(&url, &file_name);
                    }
                    PendingAction::Delete { file_name } => {
                        manager::delete_pack(&file_name);
                    }
                    PendingAction::Refresh => {
                        fetch::fetch_libraries();
                    }
                }
            }
        });

    if !open {
        let mut config = RUNTIME_CONFIG.lock();
        config.show_main_window = false;
    }
}

fn render_actions(
    ui: &Ui,
    entry: &MarkerPackEntry,
    downloads: &std::collections::HashMap<String, DownloadStatus>,
    pending_action: &mut Option<PendingAction>,
) {
    let dl_status = downloads.get(&entry.remote.file_name);

    if let Some(DownloadStatus::Downloading) = dl_status {
        ui.text_disabled("Downloading...");
    } else if let Some(DownloadStatus::Failed(ref err)) = dl_status {
        ui.text_colored(RED, "Failed");
        if ui.is_item_hovered() {
            ui.tooltip(|| ui.text_wrapped(err));
        }
    } else {
        match &entry.status {
            PackStatus::NotInstalled => {
                if ui.small_button("Download") {
                    *pending_action = Some(PendingAction::Download {
                        url: entry.remote.download.clone(),
                        file_name: entry.remote.file_name.clone(),
                    });
                }
            }
            PackStatus::Installed => {
                if ui.small_button("Delete") {
                    *pending_action = Some(PendingAction::Delete {
                        file_name: entry.remote.file_name.clone(),
                    });
                }
            }
            PackStatus::UpdateAvailable => {
                if ui.small_button("Update") {
                    *pending_action = Some(PendingAction::Update {
                        url: entry.remote.download.clone(),
                        file_name: entry.remote.file_name.clone(),
                    });
                }
                ui.same_line();
                if ui.small_button("Delete") {
                    *pending_action = Some(PendingAction::Delete {
                        file_name: entry.remote.file_name.clone(),
                    });
                }
            }
        }
    }
}
