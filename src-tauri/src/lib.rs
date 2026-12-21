pub mod applog;
pub mod archive;
pub mod attachments;
pub mod autobackup;
pub mod backoff;
mod commands;
#[cfg(test)]
mod contract_tests;
pub mod db;
pub mod domain;
pub mod error;
pub mod exchange;
pub mod ids;
mod legacy_data;
pub mod notify;
#[cfg(test)]
mod parity_tests;
pub mod repo;
pub mod scheduler;
mod services;
mod startup;
pub mod state;
#[cfg(test)]
mod test_support;
mod tray;
mod window;

use std::sync::Arc;

use tauri::{Manager, webview::PageLoadEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use crate::{
    error::AppError,
    notify::{TauriFiredSink, TauriNotifier},
    scheduler::clock::SystemClock,
    state::AppState,
};

/// File name of the SQLite database inside the app data directory.
const DATABASE_FILE: &str = "agenda.sqlite";

/// When set, the app keeps its data in this directory instead of the profile folder. The E2E
/// suite uses it so that tests never touch real data.
const DATA_DIR_ENV: &str = "MIAGENDA_DATA_DIR";

/// Suffix added to the profile folder in debug builds (`tauri dev`), so development never opens or
/// migrates the database of the installed app (D-53).
const DEV_DIR_SUFFIX: &str = ".dev";

/// Picks the data directory: an explicit override wins, then a separate folder for debug builds,
/// and only release builds use the real profile folder.
fn resolve_data_dir(
    override_dir: Option<std::ffi::OsString>,
    profile_dir: std::path::PathBuf,
    debug_build: bool,
) -> std::path::PathBuf {
    if let Some(dir) = override_dir.filter(|value| !value.is_empty()) {
        return dir.into();
    }
    if !debug_build {
        return profile_dir;
    }
    let mut name = profile_dir.file_name().unwrap_or_default().to_os_string();
    name.push(DEV_DIR_SUFFIX);
    profile_dir.with_file_name(name)
}

/// The directory for the database and the safety copy of a restore.
pub(crate) fn data_dir<R: tauri::Runtime>(
    app: &impl Manager<R>,
) -> Result<std::path::PathBuf, tauri::Error> {
    Ok(resolve_data_dir(
        std::env::var_os(DATA_DIR_ENV),
        app.path().app_data_dir()?,
        cfg!(debug_assertions),
    ))
}

/// A second launch brings the open window forward instead of running a second scheduler over the
/// same database, which would repeat every reminder (D-104). Debug builds are left out: they have
/// their own data (D-53) and must be able to run beside the installed app.
#[cfg(all(windows, not(debug_assertions)))]
fn single_instance(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        window::bring_forward(app);
    }))
}

#[cfg(not(all(windows, not(debug_assertions))))]
fn single_instance(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder
}

/// What the user reads when the data cannot be opened: why, where it is, and that it is intact.
fn startup_failure_text(error: &AppError, dir: &std::path::Path) -> String {
    format!(
        "Agendo no ha podido abrir tus datos y se va a cerrar. No se ha borrado nada.\n\n\
         Motivo: {}\n\nCarpeta de datos: {}\n\n\
         Haz una copia de esa carpeta antes de cambiar nada en ella. Si tienes copias \
         automáticas, están en la subcarpeta «{}».",
        error.message(),
        dir.display(),
        autobackup::DIR_NAME
    )
}

/// Without a console a failed start would look like nothing happening: log it, say it in a
/// native dialog and only then exit. The dialog waits on its own thread because the event loop
/// has to keep running to draw it.
fn report_startup_failure(app: &tauri::App, error: &AppError, dir: &std::path::Path) {
    applog::error("app", &format!("no se pudieron abrir los datos: {error}"));
    applog::flush();
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    let handle = app.handle().clone();
    let text = startup_failure_text(error, dir);
    std::thread::spawn(move || {
        handle
            .dialog()
            .message(text)
            .title("Agendo")
            .kind(MessageDialogKind::Error)
            .blocking_show();
        handle.exit(1);
    });
}

// Si Tauri no puede arrancar no hay estado recuperable: abortar con mensaje es correcto.
#[allow(clippy::expect_used)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    startup::init();
    single_instance(tauri::Builder::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let dir = data_dir(app)?;
            applog::init(&dir.join(applog::LOG_FILE), Arc::new(SystemClock));
            applog::info("app", concat!("start, version ", env!("CARGO_PKG_VERSION")));
            match legacy_data::import(&dir) {
                Ok(Some(old)) => {
                    applog::info("app", &format!("datos copiados de {}", old.display()))
                }
                Ok(None) => {}
                Err(error) => {
                    report_startup_failure(app, &error, dir.parent().unwrap_or(&dir));
                    return Ok(());
                }
            }
            let path = dir.join(DATABASE_FILE);
            let state = match AppState::open(&path, Arc::new(SystemClock)) {
                Ok(state) => Arc::new(state),
                Err(error) => {
                    report_startup_failure(app, &error, &dir);
                    return Ok(());
                }
            };
            // Files that no note uses any more (past a grace period) are removed at start-up; a
            // failure here is not worth stopping the app for, the next start tries again.
            if let Ok(dir) = commands::attachments::dir(app.handle())
                && let Err(error) = attachments::collect_orphans(&state, &dir)
            {
                applog::warn("attachments", &format!("limpieza pendiente: {error}"));
            }
            // A focus session that ran out, or was paused, while the app was closed ends here.
            if let Err(error) = services::focus::recover_orphans(&state) {
                applog::warn("focus", &format!("sesión sin recuperar: {error}"));
            }
            app.manage(Arc::clone(&state));
            tauri::async_runtime::spawn(autobackup::run(Arc::clone(&state), data_dir(app)?));
            let handle = app.handle().clone();
            notify::install_actions(&handle, Arc::clone(&state));
            tray::install(&handle);
            tauri::async_runtime::spawn(scheduler::run(
                state,
                Arc::new(TauriNotifier(handle.clone())),
                Arc::new(TauriFiredSink(handle)),
            ));
            if let Some(window) = app.get_webview_window("main") {
                window::restore(&window, &dir);
            }
            startup::mark("setup_done");
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && let Some(webview) = window.app_handle().get_webview_window(window.label())
                && let Ok(dir) = data_dir(window.app_handle())
            {
                window::remember(&webview, &dir);
                if tray::keeps_running(window.app_handle()) && webview.hide().is_ok() {
                    api.prevent_close();
                    tray::explain_once(window.app_handle());
                }
            }
        })
        .on_page_load(|_webview, payload| match payload.event() {
            PageLoadEvent::Started => startup::mark("page_load_started"),
            PageLoadEvent::Finished => startup::mark("page_load_finished"),
        })
        .invoke_handler(tauri::generate_handler![
            commands::startup::startup_mark,
            commands::window::window_set_effect,
            commands::tasks::tasks_list,
            commands::tasks::tasks_list_all,
            commands::tasks::task_create,
            commands::tasks::task_update,
            commands::tasks::task_set_completed,
            commands::tasks::task_move,
            commands::tasks::task_delete,
            commands::tasks::task_restore,
            commands::tasks::trash_list,
            commands::events::events_list,
            commands::events::events_trash_list,
            commands::events::event_get,
            commands::events::event_create,
            commands::events::event_update,
            commands::events::event_delete,
            commands::events::event_restore,
            commands::habits::habits_list,
            commands::habits::habits_trash_list,
            commands::habits::habit_create,
            commands::habits::habit_update,
            commands::habits::habit_delete,
            commands::habits::habit_restore,
            commands::habits::habit_set_done,
            commands::habits::habit_logs,
            commands::summary::summary_week,
            commands::summary::summary_export_markdown,
            commands::focus::focus_current,
            commands::focus::focus_start,
            commands::focus::focus_stop,
            commands::focus::focus_list,
            commands::focus::focus_totals,
            commands::focus::focus_task_entries,
            commands::focus::focus_add_manual,
            commands::focus::focus_delete_entry,
            commands::focus::focus_pause,
            commands::focus::focus_resume,
            commands::focus::focus_discard,
            commands::focus::focus_switch,
            commands::search::search,
            commands::search::search_all,
            commands::tags::tag_list,
            commands::tags::tag_upsert,
            commands::tags::tag_delete,
            commands::tags::tag_merge,
            commands::tags::task_tags_set,
            commands::folders::folder_list,
            commands::folders::folder_upsert,
            commands::folders::folder_delete,
            commands::notes::notes_list,
            commands::notes::note_get,
            commands::notes::note_titles,
            commands::notes::note_backlinks,
            commands::notes::notes_orphans,
            commands::notes::note_create,
            commands::note_reminders::note_reminder_get,
            commands::note_reminders::note_reminder_set,
            commands::versions::note_versions_list,
            commands::versions::note_version_get,
            commands::versions::note_version_restore,
            commands::templates::template_list,
            commands::templates::template_save,
            commands::templates::template_delete,
            commands::notes::note_daily_open,
            commands::notes::note_update,
            commands::notes::note_set_pinned,
            commands::notes::note_move,
            commands::notes::note_tags_set,
            commands::notes::note_delete,
            commands::notes::note_restore,
            commands::notes::note_trash_get,
            commands::notes::notes_trash_list,
            commands::reminders::reminders_set,
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::attachments::attachment_add,
            commands::attachments::attachment_read,
            commands::backup::backup_create,
            commands::backup::backup_restore,
            commands::exchange::export_notes,
            commands::exchange::export_json,
            commands::exchange::import_markdown,
            commands::exchange::import_enex,
            commands::autostart::autostart_get,
            commands::autostart::autostart_set,
            commands::info::app_info
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|handle, event| {
            let Some(state) = handle.try_state::<Arc<AppState>>() else {
                return;
            };
            // Only on the real exit (not on a request that could still be cancelled): the
            // background loops stop, a copy in progress is allowed to end (at most 5 s) and
            // SQLite refreshes its planner statistics once on the way out (A2-02).
            if matches!(event, tauri::RunEvent::Exit) {
                state.begin_shutdown();
                state.wait_for_background_work(std::time::Duration::from_secs(5));
                state.db.optimize();
                applog::info("app", "exit");
                applog::flush();
            }
        });
}

#[cfg(test)]
mod startup_failure_tests {
    use super::{AppError, startup_failure_text};

    #[test]
    fn the_message_says_why_where_and_that_nothing_was_deleted() {
        let error = AppError::Db("el archivo está dañado".into());
        let text = startup_failure_text(&error, std::path::Path::new("datos"));
        for part in [
            "el archivo está dañado",
            "datos",
            "No se ha borrado nada",
            "backups",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(!text.contains("DB:"), "the code is not for the user");
    }
}

#[cfg(test)]
mod data_dir_tests {
    use super::resolve_data_dir;
    use std::path::PathBuf;

    fn profile() -> PathBuf {
        PathBuf::from("AppData").join("io.github.cluqdom1304.agendo")
    }

    #[test]
    fn release_builds_use_the_profile_folder() {
        assert_eq!(resolve_data_dir(None, profile(), false), profile());
    }

    #[test]
    fn debug_builds_use_a_separate_folder() {
        let dir = resolve_data_dir(None, profile(), true);
        assert_eq!(
            dir,
            PathBuf::from("AppData").join("io.github.cluqdom1304.agendo.dev")
        );
        assert_ne!(dir, profile());
    }

    #[test]
    fn an_explicit_override_wins_in_both_builds() {
        for debug in [true, false] {
            let dir = resolve_data_dir(Some("scratch".into()), profile(), debug);
            assert_eq!(dir, PathBuf::from("scratch"));
        }
    }

    #[test]
    fn an_empty_override_is_ignored() {
        assert_eq!(
            resolve_data_dir(Some("".into()), profile(), false),
            profile()
        );
    }
}
