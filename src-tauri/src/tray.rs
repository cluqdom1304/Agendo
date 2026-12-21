//! Icon in the notification area (D-105). The reminders live in this process, so closing the
//! window hides it instead of ending them; «Salir» in the icon's menu is the real exit.

use std::sync::Arc;

use tauri::{AppHandle, Manager, Runtime};
#[cfg(windows)]
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::{
    applog,
    error::AppResult,
    notify::{Notification, Notifier, TauriNotifier},
    repo::settings,
    state::AppState,
};

/// Setting: `on` (also when missing) or `off`.
pub const CLOSE_KEY: &str = "close_to_tray";
pub const CLOSE_VALUES: [&str; 2] = ["on", "off"];
/// Written by the app once it has explained where the window went.
const HINT_KEY: &str = "close_to_tray_explained";

/// Marks that the icon exists: without it a hidden window could not be brought back.
struct TrayReady;

/// Whether the user wants the app to go on after closing the window.
fn wanted(state: &AppState) -> AppResult<bool> {
    let value = state.db.read(|conn| Ok(settings::get(conn, CLOSE_KEY)?))?;
    Ok(value.as_deref() != Some("off"))
}

/// True the first time only, so the explanation is given once.
fn first_time(state: &AppState) -> AppResult<bool> {
    state.db.write(|tx| {
        if settings::get(tx, HINT_KEY)?.is_some() {
            return Ok(false);
        }
        settings::set(tx, HINT_KEY, "1")?;
        Ok(true)
    })
}

pub fn install<R: Runtime>(app: &AppHandle<R>) {
    match build(app) {
        Ok(true) => {
            app.manage(TrayReady);
        }
        Ok(false) => {}
        Err(error) => applog::warn(
            "tray",
            &format!("sin icono; al cerrar la ventana se sale: {error}"),
        ),
    }
}

#[cfg(windows)]
fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<bool> {
    let open = MenuItem::with_id(app, "open", "Abrir Agendo", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Agendo")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => crate::window::bring_forward(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::window::bring_forward(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(true)
}

/// Only Windows has the icon: elsewhere it would need extra system libraries.
#[cfg(not(windows))]
fn build<R: Runtime>(_app: &AppHandle<R>) -> tauri::Result<bool> {
    Ok(false)
}

/// Whether closing the window must only hide it.
pub fn keeps_running<R: Runtime>(app: &AppHandle<R>) -> bool {
    if app.try_state::<TrayReady>().is_none() {
        return false;
    }
    app.try_state::<Arc<AppState>>()
        .is_some_and(|state| wanted(&state).unwrap_or(true))
}

/// The first time the window hides, says that the app goes on and how to quit it.
pub fn explain_once<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(state) = app.try_state::<Arc<AppState>>() else {
            return;
        };
        let shown = first_time(&state).and_then(|first| {
            if !first {
                return Ok(());
            }
            TauriNotifier(app.clone()).show(&Notification {
                title: "Agendo sigue abierto".into(),
                body: "Tus avisos seguirán sonando. Para cerrarlo del todo, pulsa con el botón \
                       derecho en su icono, junto al reloj, y elige «Salir»."
                    .into(),
                task_id: None,
                note_id: None,
                event_id: None,
            })
        });
        if let Err(error) = shown {
            applog::warn("tray", &format!("aviso de cierre sin mostrar: {error}"));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{commands::settings as setting_commands, state::test_state};

    #[test]
    fn closing_keeps_the_app_unless_the_user_turned_it_off() {
        let (state, _) = test_state();
        assert!(wanted(&state).expect("default"));
        setting_commands::set(&state, CLOSE_KEY, "off").expect("off");
        assert!(!wanted(&state).expect("off"));
        setting_commands::set(&state, CLOSE_KEY, "on").expect("on");
        assert!(wanted(&state).expect("on"));
        assert!(setting_commands::set(&state, CLOSE_KEY, "quizás").is_err());
    }

    #[test]
    fn the_explanation_is_given_once() {
        let (state, _) = test_state();
        assert!(first_time(&state).expect("first"));
        assert!(!first_time(&state).expect("second"));
    }
}
