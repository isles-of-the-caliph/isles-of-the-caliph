//! Native trainer-style front end. All disk work is off the render thread.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use isles_installer::{
    discovery, manage,
    status::{self, Kind, Status},
};
use ply_engine::prelude::*;
mod music;
mod window_drag;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Sender},
    thread,
    time::{Duration, Instant},
};

static GAME_FONT: FontAsset = FontAsset::Bytes {
    file_name: "GameArial-Regular.ttf",
    data: include_bytes!("../assets/GameArial-Regular.ttf"),
};
const INK: i32 = 0x210e12;
const PANEL: i32 = 0x282519;
const GOLD: i32 = 0xe1a05b;
const MUTED: i32 = 0xb59a78;
const CREAM: i32 = 0xffdf9d;
const GREEN: i32 = 0xa0d89c;
const RED: i32 = 0xffa07a;
#[derive(Clone, Copy)]
enum Action {
    Browse,
    ToggleMute,
    Patch,
    Unpatch,
    Refresh,
    Exit,
}
struct Reply {
    path: Option<PathBuf>,
    status: Status,
    note: Option<String>,
    error: bool,
}
fn inspect(path: Option<PathBuf>, note: Option<String>, error: bool) -> Reply {
    let status = path
        .as_ref()
        .map(|p| status::inspect(p).unwrap_or_else(|e| Status::blocked(e.to_string())))
        .unwrap_or_else(Status::missing);
    Reply {
        path,
        status,
        note,
        error,
    }
}
fn work(action: Action, path: Option<PathBuf>, tx: Sender<Reply>) {
    thread::spawn(move || {
        let result = match action {
            Action::Browse => {
                let mut dialog =
                    rfd::FileDialog::new().set_title("Choose your Islands of the Caliph folder");
                if let Some(path) = &path {
                    dialog = dialog.set_directory(path);
                }
                match dialog.pick_folder() {
                    Some(selected) => {
                        let note = if selected.join("RPG_001.exe").is_file() {
                            discovery::save_path(&selected)
                                .err()
                                .map(|e| format!("Folder selected, but could not remember it: {e}"))
                        } else {
                            None
                        };
                        let error = note.is_some();
                        inspect(Some(selected), note, error)
                    }
                    None => inspect(path, Some("Folder selection cancelled.".into()), false),
                }
            }
            Action::Refresh => inspect(path.or_else(discovery::discover), None, false),
            Action::Patch | Action::Unpatch => {
                if let Some(root) = &path {
                    match manage(
                        if matches!(action, Action::Patch) {
                            "install"
                        } else {
                            "restore"
                        },
                        root,
                    ) {
                        Ok(()) => inspect(
                            path,
                            Some(
                                if matches!(action, Action::Patch) {
                                    "Patch complete. Launch the game normally through Steam."
                                } else {
                                    "Original game restored. Your saves and profiles were kept."
                                }
                                .into(),
                            ),
                            false,
                        ),
                        Err(error) => inspect(path, Some(error.to_string()), true),
                    }
                } else {
                    inspect(path, Some("Choose a game folder first.".into()), true)
                }
            }
            Action::Exit | Action::ToggleMute => return,
        };
        let _ = tx.send(result);
    });
}
fn window_conf() -> macroquad::conf::Conf {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("isles-launcher {}", env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }
    macroquad::conf::Conf {
        miniquad_conf: miniquad::conf::Conf {
            window_title: "Isles of the Caliph".into(),
            window_width: 640,
            window_height: 288,
            // Only the application may resize to fit a temporary message.
            window_resizable: false,
            high_dpi: true,
            sample_count: 4,
            platform: miniquad::conf::Platform {
                linux_backend: miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
fn rgba(hex: i32) -> MacroquadColor {
    MacroquadColor::from_rgba(
        ((hex >> 16) & 255) as u8,
        ((hex >> 8) & 255) as u8,
        (hex & 255) as u8,
        255,
    )
}
fn backdrop(texture: &Texture2D) {
    clear_background(rgba(INK));
    let (w, h) = (screen_width(), screen_height());
    // Keep the scenic header and bottom carved border at their normal size
    // when progress or error details expand the window.
    let scale = texture.height() / 288.;
    for (source_y, source_h, y, height) in [
        (0., 144., 0., 144.),
        (144., 130., 144., h - 158.),
        (274., 14., h - 14., 14.),
    ] {
        draw_texture_ex(
            texture,
            0.,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, height)),
                source: Some(macroquad::math::Rect::new(
                    0.,
                    source_y * scale,
                    texture.width(),
                    source_h * scale,
                )),
                ..Default::default()
            },
        );
    }
}
fn carved_frame(bounds: ply_engine::math::BoundingBox, color: i32) {
    let (x, y, w, h) = (bounds.x, bounds.y, bounds.width, bounds.height);
    draw_rectangle_lines(x + 3., y + 3., w - 6., h - 6., 1., rgba(color));
    for (cx, cy, dx, dy) in [
        (x + 4., y + 4., 1., 1.),
        (x + w - 5., y + 4., -1., 1.),
        (x + 4., y + h - 5., 1., -1.),
        (x + w - 5., y + h - 5., -1., -1.),
    ] {
        draw_line(cx, cy, cx + dx * 5., cy, 1., rgba(color));
        draw_line(cx, cy, cx, cy + dy * 5., 1., rgba(color));
        draw_rectangle(cx + dx * 2., cy + dy * 2., 2., 2., rgba(color));
    }
}
struct Button<'a> {
    id: &'static str,
    label: &'a str,
    action: Action,
    enabled: bool,
    highlight: bool,
    primary: bool,
}
fn button(ui: &mut Ui<'_, ()>, b: Button<'_>, tx: &Sender<Action>) {
    let sender = tx.clone();
    let enabled = b.enabled;
    let action = b.action;
    let border = if b.highlight && enabled {
        CREAM
    } else if enabled {
        GOLD
    } else {
        0x664735
    };
    let background = if b.primary && enabled {
        if b.highlight {
            0x9a482a
        } else {
            0x76321f
        }
    } else if b.highlight && enabled {
        0x843c25
    } else {
        if enabled {
            0x632719
        } else {
            0x38221b
        }
    };
    ui.element()
        .id(b.id)
        .width(grow!())
        .height(grow!())
        .background_color(background)
        .border(|v| v.all(1).color(border).position(Inside))
        .layout(|l| {
            l.direction(TopToBottom)
                .align(CenterX, CenterY)
                .gap(7)
                .padding(8)
        })
        .on_release(move |_, _| {
            if enabled {
                let _ = sender.send(action);
            }
        })
        .children(|ui| {
            ui.text(b.label, |t| {
                t.font_size(16).color(if enabled { CREAM } else { MUTED })
            });
        });
}
// Explicit line breaks avoid the rendering artifacts observed in Ply 1.1
// when automatic word wrapping handles changing status messages.
fn lines(text: &str, columns: usize) -> String {
    let mut result = String::new();
    let mut column = 0;
    for c in text.chars() {
        if c == '\n' {
            result.push(c);
            column = 0;
            continue;
        }
        if column == columns {
            result.push('\n');
            column = 0;
        }
        // Paths and errors are literal text, even with Ply styling enabled.
        if matches!(c, '\\' | '{' | '}' | '|') {
            result.push('\\');
        }
        result.push(c);
        column += 1;
    }
    result
}
fn arguments() -> (Option<PathBuf>, Option<PathBuf>, Option<u64>) {
    let mut args = std::env::args_os().skip(1);
    let (mut game, mut capture, mut frames) = (None, None, None);
    while let Some(arg) = args.next() {
        if arg == "--game" {
            game = args.next().map(PathBuf::from);
        } else if arg == "--screenshot" {
            capture = args.next().map(PathBuf::from);
        } else if arg == "--frames" {
            frames = args
                .next()
                .and_then(|n| n.to_str().and_then(|n| n.parse().ok()));
        }
    }
    (game, capture, frames)
}
#[macroquad::main(window_conf)]
async fn main() {
    let (initial, capture, frame_limit) = arguments();
    let mut ply = Ply::<()>::new(&GAME_FONT).await;
    let backdrop_texture = Texture2D::from_file_with_format(
        include_bytes!("../assets/ember-caravan.png"),
        Some(ImageFormat::Png),
    );
    backdrop_texture.set_filter(FilterMode::Nearest);
    let measured_font = macroquad::text::load_ttf_font_from_bytes(include_bytes!(
        "../assets/GameArial-Regular.ttf"
    ))
    .expect("embedded game font");
    let (actions_tx, actions_rx) = mpsc::channel();
    let (reply_tx, reply_rx) = mpsc::channel();
    let mut current = Reply {
        path: initial.clone(),
        status: Status::missing(),
        note: None,
        error: false,
    };
    let mut busy = Some(Action::Refresh);
    let mut last_check = Instant::now();
    let mut frame = 0;
    let mut music = music::Music::new();
    let mut showing_message = false;
    let mut last_dpi = screen_dpi_scale();
    let mut drag_anchor = None;
    let mut native_drag = false;
    let pointer = window_drag::Pointer::new();
    let mut last_drag_position = None;
    work(Action::Refresh, initial, reply_tx.clone());
    // Do not let a close request interrupt a file replacement or active dialog.
    prevent_quit();
    loop {
        while let Ok(reply) = reply_rx.try_recv() {
            if reply.note.is_none() && current.note.is_some() {
                current = Reply {
                    note: current.note.take(),
                    error: current.error,
                    ..reply
                };
            } else {
                current = reply;
            }
            busy = None;
            last_check = Instant::now();
        }
        if let Some(error) = music.error() {
            current.note = Some(error);
            current.error = true;
        }
        let patched = matches!(
            current.status.kind,
            Kind::Legacy | Kind::Patched | Kind::Update | Kind::Repair
        );
        let toggle = if patched {
            Action::Unpatch
        } else {
            Action::Patch
        };
        let mute_ready = drag_anchor.is_none() && !native_drag;
        if native_drag && !is_mouse_button_down(MouseButton::Left) {
            native_drag = false;
        }
        let controls_ready = busy.is_none() && mute_ready;
        let enabled = [
            controls_ready,
            controls_ready
                && if patched {
                    current.status.can_unpatch
                } else {
                    current.status.can_patch
                },
            controls_ready,
        ];
        if is_key_pressed(KeyCode::Q) && busy.is_none() {
            let _ = actions_tx.send(Action::Exit);
        }
        if is_quit_requested() && busy.is_none() {
            break;
        }
        while let Ok(action) = actions_rx.try_recv() {
            if matches!(action, Action::ToggleMute) {
                music.toggle();
                if current
                    .note
                    .as_deref()
                    .is_some_and(|note| note.starts_with("Music unavailable:"))
                {
                    current.note = None;
                    current.error = false;
                }
                continue;
            }
            if busy.is_some() {
                continue;
            }
            if matches!(action, Action::Exit) {
                return;
            }
            if matches!(action, Action::Patch) && !current.status.can_patch
                || matches!(action, Action::Unpatch) && !current.status.can_unpatch
            {
                continue;
            }
            current.note = None;
            current.error = false;
            busy = Some(action);
            work(action, current.path.clone(), reply_tx.clone());
        }
        if busy.is_none() && last_check.elapsed() > Duration::from_secs(8) {
            busy = Some(Action::Refresh);
            work(Action::Refresh, current.path.clone(), reply_tx.clone());
        }
        backdrop(&backdrop_texture);
        let ids = ["browse", "toggle", "exit"];
        let highlights: Vec<_> = ids.iter().map(|id| ply.pointer_over(*id)).collect();
        set_mouse_cursor(
            if ids
                .iter()
                .enumerate()
                .any(|(i, id)| enabled[i] && ply.pointer_over(*id))
                || ply.pointer_over("mute")
            {
                CursorIcon::Pointer
            } else {
                CursorIcon::Default
            },
        );
        let message = match busy {
            Some(Action::Patch) => Some("Installing… Please keep this window open."),
            Some(Action::Unpatch) => Some("Restoring… Please keep this window open."),
            Some(Action::Browse) => Some("Choose a folder in the system dialog."),
            _ if current.error => current.note.as_deref(),
            _ if matches!(
                current.status.kind,
                Kind::Blocked | Kind::Missing | Kind::Repair | Kind::Update | Kind::Legacy
            ) =>
            {
                Some(current.status.detail.as_str())
            }
            _ => None,
        };
        let dpi = screen_dpi_scale();
        if showing_message != message.is_some() || dpi != last_dpi {
            last_dpi = dpi;
            drag_anchor = None;
            last_drag_position = None;
            showing_message = message.is_some();
            request_new_screen_size(640., if showing_message { 323. } else { 288. });
        }
        // Exclude controls even when disabled. A gesture remains a drag when
        // it crosses a button, and buttons stay disabled through its release.
        let screen_pointer = pointer.as_ref().and_then(window_drag::Pointer::position);
        if is_mouse_button_pressed(MouseButton::Left)
            && !ids.iter().any(|id| ply.pointer_over(*id))
            && !ply.pointer_over("game-path")
            && !ply.pointer_over("mute")
        {
            #[cfg(target_os = "linux")]
            if miniquad::window::is_wayland() {
                native_drag = true;
                miniquad::window::start_window_drag();
            }
            #[cfg(target_os = "windows")]
            {
                native_drag = true;
                miniquad::window::start_window_drag();
            }
            if let Some((x, y, true)) = screen_pointer {
                let (window_x, window_y) = miniquad::window::get_window_position();
                drag_anchor = Some((x, y, window_x as i32, window_y as i32));
                last_drag_position = Some((window_x as i32, window_y as i32));
            }
        }
        match (drag_anchor, screen_pointer) {
            (Some((start_x, start_y, window_x, window_y)), Some((x, y, true))) => {
                let destination = (window_x + x - start_x, window_y + y - start_y);
                if last_drag_position != Some(destination) {
                    miniquad::window::set_window_position(
                        destination.0 as u32,
                        destination.1 as u32,
                    );
                    last_drag_position = Some(destination);
                }
            }
            _ => drag_anchor = None,
        }
        let mut ui = ply.begin();
        ui.element().width(grow!()).height(grow!()).layout(|l|l.padding(30).direction(TopToBottom).gap(10)).children(|ui|{
            ui.element().width(grow!()).height(fixed!(106.)).layout(|l|l.direction(TopToBottom).align(CenterX,Top)).children(|ui|{
                for (text, size, height) in [
                    ("ISLES OF THE", 13, 20.),
                    ("CALIPH", 38, 70.),
                ] {
                    let width = macroquad::text::measure_text(text, Some(&measured_font), size, 1.).width;
                    ui.element().width(fixed!(width)).height(fixed!(height)).layout(|l|l.align(Left,CenterY)).children(|ui|{
                        ui.text(text, |t|t.font(&GAME_FONT).font_size(size).wrap_mode(WrapMode::Newline).color(if size==13 {GOLD}else{CREAM}));
                    });
                }
                ui.text("v0.1.23 [Alpha]",|t|t.font_size(10).color(GOLD));
            });
            ui.element().width(grow!()).height(fixed!(59.)).layout(|l|l.direction(TopToBottom).gap(6)).children(|ui|{
                ui.element().width(grow!()).height(fixed!(14.)).layout(|l|l.direction(LeftToRight).align(Left,CenterY)).children(|ui|{
                    ui.text("GAME DIRECTORY",|t|t.font_size(10).color(GOLD));
                    ui.element().width(grow!()).height(fixed!(1.)).empty();
                    let sender = actions_tx.clone();
                    let can_toggle = mute_ready;
                    ui.element().id("mute").width(fixed!(100.)).height(grow!()).layout(|l|l.direction(LeftToRight).gap(7).align(Left,CenterY))
                        .on_release(move |_,_|{if can_toggle {let _=sender.send(Action::ToggleMute);}}).children(|ui|{
                            ui.element().id("mute-check").width(fixed!(12.)).height(fixed!(12.)).background_color(0x180e0e).border(|b|b.all(1).color(GOLD).position(Inside)).empty();
                            ui.text("Mute",|t|t.font_size(11).color(CREAM));
                        });
                });
                ui.element().width(grow!()).height(grow!()).layout(|l|l.direction(LeftToRight).gap(8)).children(|ui|{
                    ui.element().id("game-path").width(grow!()).height(grow!()).background_color(0x180e0e).border(|b|b.all(1).color(0x976044).position(Inside)).layout(|l|l.padding(8).align(Left,CenterY)).overflow(|o|o.scroll_y()).children(|ui|{
                        ui.text(&lines(&current.path.as_ref().map(|p|p.display().to_string()).unwrap_or_else(||"No installation found. Choose your game folder.".into()),68),|t|t.font_size(11).wrap_mode(WrapMode::Newline).color(if current.path.is_some(){CREAM}else{MUTED}));
                    });
                    ui.element().width(fixed!(100.)).height(grow!()).children(|ui|button(ui,Button{id:"browse",label:"Browse",action:Action::Browse,enabled:enabled[0],highlight:highlights[0],primary:false},&actions_tx));
                });
            });
            ui.element().width(grow!()).height(fixed!(42.)).layout(|l|l.direction(LeftToRight).gap(8)).children(|ui|{
                ui.element().width(grow!()).height(grow!()).background_color(PANEL).border(|b|b.all(1).color(0x8a7949).position(Inside))
                    .layout(|l|l.padding((6,10,6,10)).direction(TopToBottom).gap(4)).children(|ui|{
                        let color=match current.status.kind{Kind::Patched=>GREEN,Kind::Blocked=>RED,_=>GOLD};
                        ui.element().width(grow!()).height(fit!()).layout(|l|l.direction(LeftToRight).gap(8).align(Left,CenterY)).children(|ui|{
                            ui.element().width(fixed!(6.)).height(fixed!(6.)).background_color(color).empty();
                            ui.text(if frame<2{"LOCATING GAME"}else{current.status.label()},|t|t.font_size(13).color(color));
                        });
                        ui.text(if current.status.running{"GAME RUNNING"}else{"GAME v1.3.4"},|t|t.font_size(10).color(MUTED));
                    });
                ui.element().width(fixed!(180.)).height(grow!()).children(|ui|button(ui,Button{id:"toggle",label:if patched{"Remove Patch"}else{"Patch Game"},action:toggle,enabled:enabled[1],highlight:highlights[1],primary:true},&actions_tx));
                ui.element().width(fixed!(100.)).height(grow!()).children(|ui|button(ui,Button{id:"exit",label:"Quit",action:Action::Exit,enabled:enabled[2],highlight:highlights[2],primary:false},&actions_tx));
            });
            if let Some(message) = message {
                ui.element().width(grow!()).height(fixed!(25.)).overflow(|o|o.scroll_y()).children(|ui|{ui.text(&lines(message,84),|t|t.font_size(11).wrap_mode(WrapMode::Newline).color(if current.error{RED}else{MUTED}));});
            }
        });
        ui.show(|_| {}).await;
        if music.muted() {
            if let Some(b) = ply.bounding_box("mute-check") {
                draw_line(b.x + 2., b.y + 6., b.x + 5., b.y + 9., 1.5, rgba(CREAM));
                draw_line(b.x + 5., b.y + 9., b.x + 10., b.y + 3., 1.5, rgba(CREAM));
            }
        }
        for (i, id) in ids.iter().enumerate() {
            if let Some(bounds) = ply.bounding_box(*id) {
                carved_frame(bounds, if enabled[i] { 0xbe713d } else { 0x664735 });
            }
        }
        frame += 1;
        if frame == 45 {
            if let Some(path) = &capture {
                get_screen_data().export_png(&path.to_string_lossy());
            }
        }
        if frame_limit.is_some_and(|limit| frame >= limit) && busy.is_none() {
            break;
        }
        next_frame().await;
    }
}
