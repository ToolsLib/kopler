use crate::update_channel::{matches_channel, newest_prerelease, Release};
use semver::Version;
use serde::Serialize;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, WebviewWindow};
use tauri_plugin_updater::{Update, UpdaterExt};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

#[derive(Default)]
pub struct UpdateState {
    pending: tauri::async_runtime::Mutex<Option<Update>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailableUpdate {
    version: String,
    notes: Option<String>,
    prerelease: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    stage: &'static str,
    downloaded: u64,
    total: Option<u64>,
}

pub fn can_install() -> bool {
    !cfg!(debug_assertions)
        && supports_bundle(
            tauri::utils::platform::bundle_type(),
            std::env::var_os("APPIMAGE").is_some(),
        )
}

fn supports_bundle(bundle: Option<tauri::utils::config::BundleType>, appimage: bool) -> bool {
    use tauri::utils::config::BundleType;
    match bundle {
        Some(BundleType::Nsis | BundleType::Msi | BundleType::App | BundleType::Dmg) => true,
        Some(BundleType::AppImage) => appimage,
        _ => false,
    }
}

fn main_only(window: &WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Updates are managed in the main window.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::supports_bundle;
    use tauri::utils::config::BundleType;

    #[test]
    fn inherited_appimage_environment_does_not_enable_other_package_types() {
        assert!(!supports_bundle(Some(BundleType::Deb), true));
        assert!(!supports_bundle(Some(BundleType::Rpm), true));
        assert!(!supports_bundle(None, true));
        assert!(!supports_bundle(Some(BundleType::AppImage), false));
        assert!(supports_bundle(Some(BundleType::AppImage), true));
        assert!(supports_bundle(Some(BundleType::Nsis), false));
        assert!(supports_bundle(Some(BundleType::App), false));
    }
}

#[tauri::command]
pub async fn set_include_prereleases(
    app: AppHandle,
    window: WebviewWindow,
    state: tauri::State<'_, UpdateState>,
    enabled: bool,
) -> Result<(), String> {
    main_only(&window)?;
    let mut pending = state
        .pending
        .try_lock()
        .map_err(|_| "An update operation is already running.")?;
    crate::desktop::database(app, move |db| db.save_include_prereleases(enabled)).await?;
    *pending = None;
    Ok(())
}

async fn check_manifest(
    app: &AppHandle,
    expected: Option<&Version>,
) -> Result<Option<Update>, String> {
    let mut builder = app
        .updater_builder()
        .version_comparator(|current, release| release.version.cmp_precedence(&current).is_gt())
        .timeout(Duration::from_secs(20));
    if let Some(version) = expected {
        // Never follow a manifest URL supplied by the release listing.
        let endpoint = tauri::Url::parse(&format!(
            "https://github.com/ToolsLib/kopler/releases/download/v{version}/latest.json"
        ))
        .map_err(|error| error.to_string())?;
        builder = builder
            .endpoints(vec![endpoint])
            .map_err(|error| error.to_string())?;
    }
    let updater = builder.build().map_err(|error| error.to_string())?;
    let mut update = updater
        .check()
        .await
        .map_err(|error| format!("Could not check GitHub for updates: {error}"))?;
    if let Some(update) = update.as_mut() {
        let version = Version::parse(&update.version).map_err(|error| error.to_string())?;
        if !matches_channel(&version, expected) {
            return Err("The update version does not match the selected release.".into());
        }
        let url = &update.download_url;
        if url.scheme() != "https"
            || url.host_str() != Some("github.com")
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || !url.path().starts_with(&format!(
                "/ToolsLib/kopler/releases/download/v{}/",
                update.version
            ))
        {
            return Err("The update package is not from the expected GitHub release.".into());
        }
        update.timeout = Some(Duration::from_secs(600));
    }
    Ok(update)
}

async fn preview_after(app: &AppHandle, floor: &Version) -> Result<Option<Update>, String> {
    let releases = reqwest::Client::builder()
        .user_agent(concat!("Kopler/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?
        .get("https://api.github.com/repos/ToolsLib/kopler/releases?per_page=100")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| format!("Could not list GitHub releases: {e}"))?
        .json::<Vec<Release>>()
        .await
        .map_err(|e| e.to_string())?;
    let Some(version) = newest_prerelease(&releases, floor) else {
        return Ok(None);
    };
    check_manifest(app, Some(&version)).await
}

pub async fn find_update(
    app: &AppHandle,
    include_prereleases: bool,
) -> Result<Option<(Update, bool)>, String> {
    // Always check the configured stable feed first. This also initializes the
    // updater's shared rustls provider before the optional GitHub API request.
    let stable = check_manifest(app, None).await;
    if include_prereleases {
        let floor = match &stable {
            Ok(Some(update)) => Version::parse(&update.version).map_err(|e| e.to_string())?,
            _ => app.package_info().version.clone(),
        };
        match preview_after(app, &floor).await {
            Ok(Some(update)) => return Ok(Some((update, true))),
            // A rate limit or broken preview must not hide a valid stable update.
            Err(error) if !matches!(stable, Ok(Some(_))) => return Err(error),
            _ => {}
        }
    }
    stable.map(|update| update.map(|u| (u, false)))
}

#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    window: WebviewWindow,
    state: tauri::State<'_, UpdateState>,
) -> Result<Option<AvailableUpdate>, String> {
    main_only(&window)?;
    let mut pending = state
        .pending
        .try_lock()
        .map_err(|_| "An update operation is already running.")?;
    *pending = None;
    let enabled = crate::desktop::database(app.clone(), |db| db.include_prereleases()).await?;
    let Some((update, prerelease)) = find_update(&app, enabled).await? else {
        return Ok(None);
    };
    let available = AvailableUpdate {
        version: update.version.clone(),
        notes: update.body.clone(),
        prerelease,
    };
    *pending = Some(update);
    Ok(Some(available))
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    window: WebviewWindow,
    state: tauri::State<'_, UpdateState>,
) -> Result<(), String> {
    main_only(&window)?;
    if !can_install() {
        return Err("Install this update using the package from GitHub Releases.".into());
    }
    let pending = state
        .pending
        .try_lock()
        .map_err(|_| "An update operation is already running.")?;
    let update = pending
        .as_ref()
        .ok_or("Check for updates before installing.")?;
    let mut downloaded = 0_u64;
    let mut last_emit = Instant::now() - Duration::from_secs(1);
    let _ = app.emit_to(
        "main",
        "update-progress",
        Progress {
            stage: "downloading",
            downloaded,
            total: None,
        },
    );
    let bytes = update
        .download(
            |length, total| {
                downloaded += length as u64;
                if last_emit.elapsed() >= Duration::from_millis(100) || total == Some(downloaded) {
                    let _ = app.emit_to(
                        "main",
                        "update-progress",
                        Progress {
                            stage: "downloading",
                            downloaded,
                            total,
                        },
                    );
                    last_emit = Instant::now();
                }
            },
            || {
                let _ = app.emit_to(
                    "main",
                    "update-progress",
                    Progress {
                        stage: "verifying",
                        downloaded: 0,
                        total: None,
                    },
                );
            },
        )
        .await
        .map_err(|error| format!("The update could not be downloaded or verified: {error}"))?;
    app.save_window_state(StateFlags::SIZE | StateFlags::POSITION)
        .map_err(|error| error.to_string())?;
    let _ = app.emit_to(
        "main",
        "update-progress",
        Progress {
            stage: "installing",
            downloaded: 0,
            total: None,
        },
    );
    // The main UI flushes drafts and edits and becomes read-only before invoking this command.
    // The updater verifies both the signature and the signed version before replacing files.
    update
        .install(bytes)
        .map_err(|error| format!("The update could not be installed: {error}"))?;
    #[cfg(not(windows))]
    app.restart();
    #[cfg(windows)]
    Ok(())
}
