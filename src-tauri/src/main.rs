#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod store;

use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{
        mpsc::{self, RecvTimeoutError, Sender},
        Mutex, MutexGuard,
    },
    thread,
    time::Duration,
};
use store::{Book, Layer, Note, Position};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, LogicalSize, Manager, PhysicalPosition, RunEvent, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

/// The window that shows the saved note.
const NOTE: &str = "note";
/// Copies for the memory test. They are never saved.
const TEST_PREFIX: &str = "test-";
const TEST_COPIES: i32 = 7;
/// Paper plus the clear margin for the tape, flower and tilt.
const WIDTH: f64 = 300.0;
const HEIGHT: f64 = 330.0;
const SAVE_DELAY: Duration = Duration::from_millis(500);

struct Shared {
    path: PathBuf,
    book: Mutex<Book>,
    changed: Sender<()>,
}

impl Shared {
    fn book(&self) -> MutexGuard<'_, Book> {
        self.book.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Changes the saved note, then asks for a save if anything is different.
    fn edit(&self, change: impl FnOnce(&mut Note)) {
        let mut book = self.book();
        let before = book.notes[0].clone();
        change(&mut book.notes[0]);
        if book.notes[0] != before {
            let _ = self.changed.send(());
        }
    }

    fn save(&self) -> std::io::Result<()> {
        let book = self.book().clone();
        store::save(&self.path, &book)
    }
}

#[derive(Serialize)]
struct View {
    title: String,
    text: String,
    pinned: bool,
}

fn is_test(window: &WebviewWindow) -> bool {
    window.label().starts_with(TEST_PREFIX)
}

#[tauri::command]
fn read_note(window: WebviewWindow, shared: State<Shared>) -> View {
    if is_test(&window) {
        return View {
            title: "Test note".into(),
            text: "One of 7 extra notes for the memory test.\nThis one is not saved.".into(),
            pinned: false,
        };
    }
    let book = shared.book();
    let note = &book.notes[0];
    View {
        title: note.title.clone(),
        text: note.text.clone(),
        pinned: note.layer == Layer::Top,
    }
}

/// The page calls this after its first paint, so there is no white flash.
#[tauri::command]
fn show_note(window: WebviewWindow) -> tauri::Result<()> {
    window.show()
}

#[tauri::command]
fn write_note(window: WebviewWindow, shared: State<Shared>, title: String, text: String) {
    if !is_test(&window) {
        shared.edit(|note| {
            note.title = title;
            note.text = text;
        });
    }
}

#[tauri::command]
fn pin_note(window: WebviewWindow, shared: State<Shared>, pinned: bool) -> tauri::Result<()> {
    window.set_always_on_top(pinned)?;
    if !is_test(&window) {
        shared.edit(|note| note.layer = if pinned { Layer::Top } else { Layer::Normal });
    }
    Ok(())
}

#[tauri::command]
fn drag_note(window: WebviewWindow) -> tauri::Result<()> {
    window.start_dragging()
}

fn build_window(app: &AppHandle, label: &str) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App("note.html".into()))
        .title("Washi")
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .visible(false)
        .build()
}

fn open_note(app: &AppHandle) -> tauri::Result<()> {
    let (layer, saved) = {
        let shared = app.state::<Shared>();
        let book = shared.book();
        (book.notes[0].layer, book.notes[0].position)
    };
    let window = build_window(app, NOTE)?;
    window.set_always_on_top(layer == Layer::Top)?;
    match saved {
        Some(p) if on_a_screen(&window, p)? => window.set_position(PhysicalPosition::new(p.x, p.y)),
        _ => window.center(),
    }
}

/// The size of a note in real screen pixels.
fn note_size(window: &WebviewWindow) -> tauri::Result<(i32, i32)> {
    let size = LogicalSize::new(WIDTH, HEIGHT).to_physical::<i32>(window.scale_factor()?);
    Ok((size.width, size.height))
}

/// True when the middle of a note at `p` would be on a connected monitor.
fn on_a_screen(window: &WebviewWindow, p: Position) -> tauri::Result<bool> {
    let (width, height) = note_size(window)?;
    let x = p.x + width / 2;
    let y = p.y + height / 2;
    Ok(window.available_monitors()?.iter().any(|m| {
        let (at, size) = (m.position(), m.size());
        (at.x..at.x + size.width as i32).contains(&x)
            && (at.y..at.y + size.height as i32).contains(&y)
    }))
}

/// Brings the note back in front, and back on screen if a monitor is gone.
fn find_note(app: &AppHandle) {
    let Some(window) = app.get_webview_window(NOTE) else {
        return;
    };
    let _ = window.unminimize();
    let visible = window
        .outer_position()
        .and_then(|p| on_a_screen(&window, Position { x: p.x, y: p.y }));
    if !matches!(visible, Ok(true)) {
        let _ = window.center();
    }
    let _ = window.show();
    let _ = window.set_focus();
}

fn open_test_notes(app: &AppHandle) -> tauri::Result<()> {
    for i in 0..TEST_COPIES {
        let label = format!("{TEST_PREFIX}{i}");
        if app.get_webview_window(&label).is_some() {
            continue;
        }
        let window = build_window(app, &label)?;
        if let Some(screen) = window.primary_monitor()? {
            let (width, height) = note_size(&window)?;
            let across = (screen.size().width as i32 / width).max(1);
            let x = screen.position().x + (i % across) * width;
            let y = screen.position().y + (i / across) * height;
            window.set_position(PhysicalPosition::new(x, y))?;
        }
    }
    Ok(())
}

fn close_test_notes(app: &AppHandle) {
    for (_, window) in app.webview_windows() {
        if is_test(&window) {
            let _ = window.destroy();
        }
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "find", "Find my note", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "test", "Open 7 test notes", true, None::<&str>)?,
            &MenuItem::with_id(app, "untest", "Close test notes", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit Washi", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Washi")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "find" => find_note(app),
            // Building windows inside an event handler can lock up on Windows.
            "test" => {
                let app = app.clone();
                thread::spawn(move || {
                    if let Err(e) = open_test_notes(&app) {
                        eprintln!("could not open the test notes: {e}");
                    }
                });
            }
            "untest" => close_test_notes(app),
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
                find_note(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Saves half a second after the last change, away from the window thread.
fn start_saver(app: AppHandle, changes: mpsc::Receiver<()>) {
    thread::spawn(move || {
        while changes.recv().is_ok() {
            loop {
                match changes.recv_timeout(SAVE_DELAY) {
                    Ok(()) => continue,
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
            let failed = app.state::<Shared>().save().is_err();
            if let Some(window) = app.get_webview_window(NOTE) {
                let _ = window.eval(format!("window.washi.saveFailed({failed})"));
            }
        }
    });
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            find_note(app)
        }))
        .invoke_handler(tauri::generate_handler![
            read_note, show_note, write_note, pin_note, drag_note
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let path = app.path().app_data_dir()?.join("notes.json");
            let book = store::load(&path)?;
            let (changed, changes) = mpsc::channel();
            app.manage(Shared {
                path,
                book: Mutex::new(book),
                changed,
            });
            start_saver(handle.clone(), changes);
            build_tray(&handle)?;
            open_note(&handle)?;
            if std::env::args().any(|a| a == "--test-notes") {
                open_test_notes(&handle)?;
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != NOTE {
                return;
            }
            match event {
                // Windows parks minimized windows far off screen. Don't save that.
                WindowEvent::Moved(p) if !window.is_minimized().unwrap_or(false) => window
                    .state::<Shared>()
                    .edit(|note| note.position = Some(Position { x: p.x, y: p.y })),
                // Alt+F4 only hides the note. "Find my note" brings it back.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = window.hide();
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("Washi could not start");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            if let Err(e) = app.state::<Shared>().save() {
                eprintln!("could not save the note: {e}");
            }
        }
    });
}
