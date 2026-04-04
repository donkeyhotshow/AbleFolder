pub mod db;
mod alm_json;
mod scanner;
mod commands;
mod artwork;
mod cover_gen;
mod spotify;
mod soundcloud;
mod mp3;
mod supabase;
mod license;
mod als_parser;
mod link;
mod fs_watcher;
mod plugins;
mod tray;
mod updater;
mod crash_reporter;
mod work_sessions;
mod session_tracker;
mod audio_alignment;
mod project_merge;
pub mod osc_control;
pub mod samples;
pub mod archive;
pub mod lanshare;
pub mod exports;
pub mod amxd;
mod asd_parser;
pub mod utils;

mod smart_fixer;
mod time_machine;



use db::DbState;
use spotify::{SpotifyState, SpotifyInner};
use soundcloud::{SoundCloudState, SoundCloudInner};
use supabase::{SupabaseState, SupabaseClient, SyncTrigger};
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(
            tauri_plugin_log::Builder::new()
                .max_file_size(5_000_000) // 5MB
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(10))
                .build(),
        )
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().expect("Failed to get app data dir");
            let conn = db::init_db(&app_data_dir).expect("Failed to initialize database");

            // Read root_folder once at startup for the filesystem watcher.
            let root_folder = crate::db::queries::get_setting(&conn, "root_folder")
                .ok()
                .flatten();

            app.manage(DbState(Mutex::new(conn)));
            app.manage(SpotifyState(Mutex::new(SpotifyInner {
                client_token: None,
                user_auth: None,
                pkce_pending: None,
            })));
            app.manage(SoundCloudState(Mutex::new(SoundCloudInner {
                user_auth: None,
                pkce_pending: None,
            })));
            app.manage(SupabaseState(Mutex::new(SupabaseClient::new())));
            app.manage(SyncTrigger(Mutex::new(None)));
            app.manage(link::LinkManager::new());

            let app_handle = app.handle().clone();
            link::start_monitor(app_handle);

            // ── M4L Session Tracker ──
            let app_handle = app.handle().clone();
            crate::amxd::tracker_server::start_tracker(app_handle);

            // ── Lanshare Server ──
            let token = crate::lanshare::start_lanshare_server(app.handle().clone(), 5006);
            app.manage(crate::lanshare::LanshareState {
                token,
                port: 5006,
            });

            // Best-effort background scan of installed plugins on startup.
            {
                let app_handle = app.handle().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    if let Some(db_state) = app_handle.try_state::<DbState>() {
                        if let Ok(conn) = db_state.0.lock() {
                            if let Err(e) = crate::plugins::scan_installed_plugins(&conn) {
                                log::warn!("Plugin scan failed: {}", e);
                            }
                        }
                    }
                });
            }

            // Start filesystem watcher if root_folder is configured.
            if let Some(root) = root_folder {
                fs_watcher::start(app.handle().clone(), root);
            }

            // Set window icon explicitly (bundle.icon only applies to release builds)
            if let Some(window) = app.get_webview_window("main") {
                let icon_bytes = include_bytes!("../icons/icon.png");
                if let Ok(img) = image::load_from_memory(icon_bytes) {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    let icon = tauri::image::Image::new_owned(rgba.into_raw(), w, h);
                    window.set_icon(icon).ok();
                }
                // Show window after setup (prevents position flash with window-state plugin)
                window.show().ok();
            }

            // System tray: Last 5 projects, AMXD favorites, Open UI, Rescan, Quit
            let recent = crate::db::queries::get_recent_projects(&conn, 5).unwrap_or_default();
            let amxd_favorites =
                crate::db::queries::get_favorite_amxd_devices(&conn, 5).unwrap_or_default();
            if let Err(e) = tray::create(app.handle(), recent, amxd_favorites) {
                log::warn!("Tray icon setup failed: {}", e);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::scanner::scan_library,
            commands::scanner::refresh_library,
            commands::scanner::discover_untracked_projects,
            commands::scanner::add_project,
            commands::scanner::import_projects,
            commands::projects::get_projects,
            commands::projects::get_project_detail,
            commands::projects::get_project_map,
            commands::projects::scan_missing_samples,
            commands::projects::fix_missing_samples_cmd,
            commands::projects::get_project_versions,
            commands::projects::create_project_version,
            commands::projects::update_project,
            commands::projects::bulk_update_projects,
            commands::projects::get_all_genres,
            commands::projects::get_similar_projects,
            commands::tags::get_all_tags,
            commands::tags::create_tag,
            commands::tags::add_tag_to_project,
            commands::tags::remove_tag_from_project,
            commands::artwork::upload_artwork,
            commands::ableton::open_in_ableton,
            commands::ableton::open_bounces_folder,
            commands::ableton::scan_live_installations,
            commands::ableton::get_live_installations,
            commands::ableton::set_default_live_installation,
            commands::ableton::reveal_in_explorer,
            commands::bounces::get_bounces_for_project,
            commands::bounces::set_pinned_bounce,
            commands::bounces::analyze_outdated_bounces,
            commands::sets::get_sets_for_project,
            commands::sets::set_current_set,
            commands::sessions::start_session,
            commands::sessions::stop_session,
            commands::sessions::get_sessions,
            commands::sessions::get_incomplete_sessions,
            commands::sessions::resolve_session,
            commands::markers::get_markers,
            commands::markers::create_marker,
            commands::markers::update_marker,
            commands::markers::delete_marker,
            commands::tasks::get_tasks,
            commands::tasks::create_task,
            commands::tasks::update_task,
            commands::tasks::delete_task,
            commands::references::get_references,
            commands::references::create_reference,
            commands::references::update_reference,
            commands::references::delete_reference,
            commands::assets::get_assets,
            commands::assets::upload_asset,
            commands::assets::update_asset,
            commands::assets::delete_asset,
            commands::covers::generate_cover,
            commands::covers::set_cover_from_upload,
            commands::covers::set_cover_from_moodboard,
            commands::covers::toggle_cover_lock,
            commands::covers::remove_cover,
            commands::covers::get_mood_board,
            commands::covers::pin_to_mood_board,
            commands::covers::unpin_from_mood_board,
            commands::covers::reorder_mood_board,
            commands::notes::get_notes,
            commands::notes::create_note,
            commands::notes::update_note,
            commands::notes::delete_note,
            commands::snapshots::snapshots_list,
            commands::snapshots::snapshots_create_for_set_path,
            commands::snapshots::snapshots_create_by_project_id,
            commands::snapshots::snapshots_restore,
            commands::snapshots::snapshots_set_milestone,
            commands::snapshots::snapshots_diff,
            commands::spotify::spotify_search,
            commands::spotify::get_spotify_references,
            commands::spotify::add_spotify_reference,
            commands::spotify::update_spotify_reference_notes,
            commands::spotify::delete_spotify_reference,
            commands::spotify::spotify_get_auth_status,
            commands::spotify::spotify_start_login,
            commands::spotify::spotify_wait_for_callback,
            commands::spotify::spotify_get_access_token,
            commands::spotify::spotify_logout,
            commands::share::share_bounce,
            commands::archive::archive_project,
            commands::archive::archive_projects,
            commands::soundcloud::sc_get_auth_status,
            commands::soundcloud::sc_start_login,
            commands::soundcloud::sc_wait_for_callback,
            commands::soundcloud::sc_upload_bounce,
            commands::soundcloud::sc_logout,
            commands::auth::supabase_sign_up,
            commands::auth::supabase_sign_in,
            commands::auth::supabase_sign_out,
            commands::auth::supabase_get_auth_status,
            commands::auth::supabase_restore_session,
            commands::sync::get_sync_status,
            commands::sync::trigger_sync,
            commands::license::get_license_status,
            commands::license::activate_license_key,
            commands::license::deactivate_license_key,
            commands::license::get_checkout_url,
            commands::als::get_project_plugins,
            commands::als::get_project_samples,
            commands::plugins::scan_installed_plugins,
            commands::plugins::get_installed_plugins,
            commands::amxd::scan_amxd_library,
            commands::amxd::get_amxd_devices,
            commands::amxd::get_amxd_device_detail,
            commands::amxd::get_projects_using_amxd,
            commands::amxd::get_project_amxd_usage,
            commands::collections::get_collections,
            commands::collections::create_collection,
            commands::collections::update_collection,
            commands::collections::delete_collection,
            commands::collections::get_collection_projects,
            commands::collections::add_project_to_collection,
            commands::collections::remove_project_from_collection,
            commands::smart_collections::get_smart_collections,
            commands::smart_collections::create_smart_collection,
            commands::smart_collections::update_smart_collection,
            commands::smart_collections::delete_smart_collection,
            commands::smart_collections::evaluate_smart_collection,
            commands::exports::export_cue,
            commands::exports::export_markers_text,
            commands::alm::read_alm_json_for_project,
            commands::alm::write_alm_json_for_project,
            commands::batch_render::batch_render_projects,
            commands::health::recalculate_all_project_health,
            commands::health::calculate_project_health,
            commands::health::get_project_health_report,

            commands::health::get_health_dashboard_summary,
            commands::health::get_health_issues_breakdown,
            commands::samples_cmd::get_sample_repair_candidates,
            commands::samples_cmd::apply_sample_repair,
            commands::samples_cmd::consolidate_project_samples,
            commands::samples_cmd::scan_directory_for_audio,
            commands::samples_cmd::get_sample_info,

            commands::audio_analysis::analyze_audio_bpm_key,
            commands::audio_analysis::analyze_and_apply_audio_bpm_key,
            commands::audio_alignment::align_audio_files,
            commands::audio_alignment::align_audio_batch,
            commands::audio_alignment::get_alignment_settings,
            commands::audio_alignment::set_alignment_settings,
            commands::live_detector::detect_live_versions,
            commands::live_launcher::launch_live,
            commands::live_launcher::open_project_in_running_live,
            commands::live_launcher::is_live_running,
            commands::plugin_fix::fix_project_plugins,
            commands::plugin_fix::get_plugin_fix_settings,
            commands::plugin_fix::set_plugin_fix_settings,
            commands::wrapped::get_wrapped_stats,
            commands::project_merge::merge_projects,
            commands::project_merge::get_merge_options,
            commands::osc::osc_play,
            commands::osc::osc_stop,
            commands::osc::osc_set_tempo,
            commands::osc::osc_toggle_click,
            commands::updater::check_for_app_updates,
            commands::updater::download_and_install_app_update,
            commands::updater::restart_application,
            commands::updater::get_current_version,
            commands::crash_reporter::report_crash_command,
            commands::crash_reporter::cleanup_crash_reports,
            commands::ableton_prefs::get_ableton_options,
            commands::ableton_prefs::set_ableton_option,
            commands::plugin_stats::get_plugin_usage_stats,
            commands::plugin_stats::find_projects_with_plugin,
            commands::network::get_lan_ip,
            crate::lanshare::get_lanshare_status,
            get_link_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn get_link_status(state: tauri::State<'_, link::LinkManager>) -> Result<link::LinkState, String> {
    let s = state.state.lock().map_err(|e| e.to_string())?;
    Ok(s.clone())
}



