use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use crate::config::RUNTIME_CONFIG;
use crate::data::{
    FetchStatus, MarkerPackEntry, PackStatus, RemoteMarkerPack, LIBRARY,
};
use crate::manager;

pub fn fetch_libraries() {
    {
        let mut lib = LIBRARY.lock();
        if lib.fetch_status == FetchStatus::Fetching {
            return;
        }
        lib.fetch_status = FetchStatus::Fetching;
    }

    let (urls, location, auto_update) = {
        let config = RUNTIME_CONFIG.lock();
        (
            config.library_urls.clone(),
            config.markerpacks_location.clone(),
            config.auto_update,
        )
    };

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();

        let result = match rt {
            Ok(rt) => rt.block_on(fetch_all_urls(&urls)),
            Err(e) => Err(format!("Failed to create runtime: {}", e)),
        };

        match result {
            Ok(remote_packs) => {
                let local_files = scan_local_packs(&location);
                let entries: Vec<MarkerPackEntry> = remote_packs
                    .into_iter()
                    .map(|(pack, source_url)| {
                        let status = determine_status(&pack, &local_files, &location);
                        MarkerPackEntry {
                            remote: pack,
                            status,
                            source_url,
                        }
                    })
                    .collect();

                let update_packs: Vec<(String, String)> = if auto_update {
                    entries
                        .iter()
                        .filter(|e| e.status == PackStatus::UpdateAvailable)
                        .map(|e| {
                            (
                                e.remote.download.clone(),
                                e.remote.file_name.clone(),
                            )
                        })
                        .collect()
                } else {
                    Vec::new()
                };

                {
                    let mut lib = LIBRARY.lock();
                    lib.packs = entries;
                    lib.fetch_status = FetchStatus::Idle;
                }

                for (url, file_name) in update_packs {
                    manager::download_pack(&url, &file_name);
                }
            }
            Err(e) => {
                let mut lib = LIBRARY.lock();
                lib.fetch_status = FetchStatus::Error(e);
            }
        }
    });
}

async fn fetch_all_urls(
    urls: &[String],
) -> Result<Vec<(RemoteMarkerPack, String)>, String> {
    let client = reqwest::Client::new();
    let mut all_packs = Vec::new();

    for url in urls {
        let response = client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch {}: {}", url, e))?;

        let packs: Vec<RemoteMarkerPack> = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse {}: {}", url, e))?;

        for pack in packs {
            all_packs.push((pack, url.clone()));
        }
    }

    Ok(all_packs)
}

pub fn scan_local_packs(location: &str) -> HashSet<String> {
    let mut files = HashSet::new();
    if location.is_empty() {
        return files;
    }
    let path = Path::new(location);
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                files.insert(name.to_lowercase());
            }
        }
    }
    files
}

fn determine_status(
    pack: &RemoteMarkerPack,
    local_files: &HashSet<String>,
    location: &str,
) -> PackStatus {
    let lower_name = pack.file_name.to_lowercase();
    if !local_files.contains(&lower_name) {
        return PackStatus::NotInstalled;
    }

    if !pack.last_update.is_empty() && !location.is_empty() {
        let file_path = Path::new(location).join(&pack.file_name);
        if let Ok(metadata) = fs::metadata(&file_path) {
            if let Ok(modified) = metadata.modified() {
                if let Ok(remote_time) = chrono::NaiveDateTime::parse_from_str(
                    &pack.last_update,
                    "%Y-%m-%dT%H:%M:%S",
                ) {
                    let ts = remote_time.and_utc().timestamp();
                    if ts >= 0 {
                        if let Some(remote_system) = SystemTime::UNIX_EPOCH
                            .checked_add(std::time::Duration::from_secs(ts as u64))
                        {
                            if remote_system > modified {
                                return PackStatus::UpdateAvailable;
                            }
                        }
                    }
                }
            }
        }
    }

    PackStatus::Installed
}
