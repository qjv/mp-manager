use std::fs;
use std::path::Path;

use crate::config::RUNTIME_CONFIG;
use crate::data::{DownloadStatus, PackStatus, LIBRARY};

pub fn download_pack(url: &str, file_name: &str) {
    let url = url.to_string();
    let file_name = file_name.to_string();

    {
        let mut lib = LIBRARY.lock();
        lib.active_downloads
            .insert(file_name.clone(), DownloadStatus::Downloading);
    }

    std::thread::spawn(move || {
        let location = {
            let config = RUNTIME_CONFIG.lock();
            config.markerpacks_location.clone()
        };

        if location.is_empty() {
            let mut lib = LIBRARY.lock();
            lib.active_downloads.insert(
                file_name,
                DownloadStatus::Failed("Markerpacks location not set".to_string()),
            );
            return;
        }

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();

        let result = match rt {
            Ok(rt) => rt.block_on(async {
                let client = reqwest::Client::new();
                let response = client
                    .get(&url)
                    .send()
                    .await
                    .map_err(|e| format!("Download failed: {}", e))?;
                let bytes = response
                    .bytes()
                    .await
                    .map_err(|e| format!("Failed to read response: {}", e))?;

                let dest = Path::new(&location).join(&file_name);
                fs::write(&dest, &bytes)
                    .map_err(|e| format!("Failed to write file: {}", e))?;

                Ok::<(), String>(())
            }),
            Err(e) => Err(format!("Failed to create runtime: {}", e)),
        };

        let mut lib = LIBRARY.lock();
        match result {
            Ok(()) => {
                lib.active_downloads
                    .insert(file_name.clone(), DownloadStatus::Completed);
                for pack in &mut lib.packs {
                    if pack.remote.file_name == file_name {
                        pack.status = PackStatus::Installed;
                    }
                }
            }
            Err(e) => {
                lib.active_downloads
                    .insert(file_name, DownloadStatus::Failed(e));
            }
        }
    });
}

pub fn update_pack(url: &str, file_name: &str) {
    download_pack(url, file_name);
}

pub fn delete_pack(file_name: &str) {
    let file_name = file_name.to_string();

    let location = {
        let config = RUNTIME_CONFIG.lock();
        config.markerpacks_location.clone()
    };

    if location.is_empty() {
        return;
    }

    // Update state immediately so UI reflects the change
    {
        let mut lib = LIBRARY.lock();
        for pack in &mut lib.packs {
            if pack.remote.file_name == file_name {
                pack.status = PackStatus::NotInstalled;
            }
        }
        lib.active_downloads.remove(&file_name);
    }

    // File removal on background thread to avoid blocking render
    std::thread::spawn(move || {
        let path = Path::new(&location).join(&file_name);
        let _ = fs::remove_file(&path);
    });
}
