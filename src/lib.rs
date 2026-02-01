use nexus::{
    gui::{register_render, render, RenderType},
    keybind::register_keybind_with_string,
    AddonFlags,
};
use std::ffi::c_char;

mod config;
mod data;
mod fetch;
mod manager;
mod ui;

use config::{load_user_config, save_user_config, RUNTIME_CONFIG};
use ui::{render_main_window, render_settings};

extern "C-unwind" fn toggle_window_keybind(_identifier: *const c_char, is_release: bool) {
    if !is_release {
        let mut config = RUNTIME_CONFIG.lock();
        config.show_main_window = !config.show_main_window;
    }
}

nexus::export! {
    name: "Markerpack Manager",
    signature: -0x4D504D47,
    load,
    unload,
    flags: AddonFlags::None,
    // provider: UpdateProvider::GitHub,
    //update_link:  https://github.com/qjv/mp-manager",
}

fn load() {
    load_user_config();

    {
        let config = RUNTIME_CONFIG.lock();
        if !config.library_urls.is_empty() {
            drop(config);
            fetch::fetch_libraries();
        }
    }

    register_keybind_with_string("Toggle Markerpack Manager", toggle_window_keybind, "ALT+M")
        .revert_on_unload();

    register_render(RenderType::Render, render!(|ui| {
        render_main_window(ui);
    }))
    .revert_on_unload();

    register_render(RenderType::OptionsRender, render!(|ui| {
        render_settings(ui);
    }))
    .revert_on_unload();
}

fn unload() {
    save_user_config();
}
