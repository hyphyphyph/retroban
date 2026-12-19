//! The native window: its title bar, its edges for resizing and its options.

use eframe::WgpuConfiguration;
use eframe::egui::{
    Area, Context, CursorIcon, IconData, Id, Key, Modifiers, Order, Pos2, Rect, ResizeDirection,
    Role, Sense, ViewportBuilder, ViewportCommand, WidgetInfo, pos2, vec2,
};
use eframe::egui_wgpu::WgpuSetup;
use eframe::wgpu::PowerPreference;

use super::theme::{self, CONTROL_HEIGHT};
use super::title_bar::{self, Button, Press, TitleBar};
use super::widgets::{galley, menu_panel, menu_rim, menu_row, menu_text};

pub const WINDOW_TITLE: &str = "Retroban";
const SIZE: [f32; 2] = [900.0, 600.0];
/// High enough for the list of all themes.
const MIN_SIZE: [f32; 2] = [860.0, 500.0];
/// How near to its edge the window is resized.
const GRIP: f32 = 4.0;
/// How near to a corner an edge resizes both ways.
const CORNER: f32 = 20.0;

pub fn native_options() -> eframe::NativeOptions {
    let mut wgpu_options = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut wgpu_options.wgpu_setup {
        // eframe prefers the fastest GPU. In a laptop with two that is the one without
        // the screen, and copying each frame across takes far longer than drawing it.
        setup.power_preference = PowerPreference::from_env().unwrap_or(PowerPreference::LowPower);
    }
    eframe::NativeOptions {
        wgpu_options,
        viewport: ViewportBuilder::default()
            .with_title(WINDOW_TITLE)
            // Also the name of the desktop entry and the icon that xtask installs.
            .with_app_id("retroban")
            .with_icon(icon())
            .with_inner_size(SIZE)
            .with_min_inner_size(MIN_SIZE)
            // The title bar is drawn here, in the look of the theme.
            .with_decorations(false),
        ..Default::default()
    }
}

/// The icon of the window, for desktops that do not take it from the desktop entry.
fn icon() -> IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon/retroban-128.png"))
        .expect("the icon is a PNG file")
}

/// Draws the title bar and returns the rectangle below it.
///
/// It stands above every dialog, so the window can be moved and closed at any time,
/// but it is not the active one while a dialog is open (`covered`).
pub fn chrome(ctx: &Context, covered: bool) -> Rect {
    let window = ctx.content_rect();
    Area::new(Id::unique("title bar"))
        .order(Order::Tooltip)
        .fixed_pos(window.min)
        .constrain(false)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            let active = !covered && ctx.input(|i| i.focused);
            let painter = ui.painter().with_clip_rect(window);
            let bar = title_bar::paint(&painter, window, WINDOW_TITLE, active, true);
            // What is left to the edges resizes the window instead.
            let handle = bar.rect.intersect(window.shrink(GRIP));
            let drag = ui.allocate_rect(handle, Sense::CLICK | Sense::DRAG);
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            if drag.double_clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
            } else if drag.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            let menu_id = Id::unique("window menu is open");
            let now = ctx.input(|i| i.time);
            // egui can run a frame again with the same input. The click that opened the
            // menu is not to close it then.
            let was_open = ctx
                .data(|data| data.get_temp::<(f32, f64)>(menu_id))
                .filter(|(_, since)| *since < now);
            let mut menu = was_open.map(|(left, _)| left);
            if drag.secondary_clicked() {
                menu = drag.interact_pointer_pos().map(|pos| pos.x);
            }
            for &(button, rect) in &bar.buttons {
                let Some(press) = title_bar::button(ui, rect, button, active, maximized) else {
                    continue;
                };
                match (button, press) {
                    // As on the desktops that have the box.
                    (Button::Menu, Press::Twice) => {
                        menu = None;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    (Button::Menu, Press::Once) => {
                        menu = was_open.is_none().then_some(rect.left());
                    }
                    (Button::Minimise, _) => {
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                    }
                    (Button::Maximise, _) => {
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                    }
                    (Button::Close, _) => ctx.send_viewport_cmd(ViewportCommand::Close),
                }
            }
            title_bar::window_frame(&painter, window, active);
            if let Some(left) = menu
                && !window_menu(ctx, &bar, left, was_open.is_none(), maximized)
            {
                menu = None;
            }
            ctx.data_mut(|data| {
                if let Some(left) = menu {
                    data.insert_temp(menu_id, (left, was_open.map_or(now, |(_, since)| since)));
                } else {
                    data.remove::<(f32, f64)>(menu_id);
                }
            });
            // The buttons reach the edge in some themes, and are not to resize the window.
            let pointer = ctx.input(|i| i.pointer.hover_pos());
            let on_button =
                pointer.is_some_and(|pos| bar.buttons.iter().any(|(_, rect)| rect.contains(pos)));
            if !maximized && !on_button {
                resize_edges(ctx, window);
            }
            bar.body
        })
        .inner
}

/// What the menu of the window offers, and what each row is called.
fn commands(maximized: bool) -> [(&'static str, &'static str, ViewportCommand); 3] {
    let size = if maximized {
        ("Restore", "Restore the window")
    } else {
        ("Maximise", "Maximise the window")
    };
    [
        (
            "Minimise",
            "Minimise the window",
            ViewportCommand::Minimized(true),
        ),
        (size.0, size.1, ViewportCommand::Maximized(!maximized)),
        ("Close", "Close the window", ViewportCommand::Close),
    ]
}

/// Shows the open menu of the window below the title bar. It reaches what the title bar
/// of a theme has no button for.
fn window_menu(ctx: &Context, bar: &TitleBar, left: f32, opened: bool, maximized: bool) -> bool {
    const WIDTH: f32 = 130.0;
    let look = theme::of(ctx);
    let commands = commands(maximized);
    // A press on the box is a click on it, which closes the menu itself.
    let boxes = bar
        .buttons
        .iter()
        .filter(|(button, _)| *button == Button::Menu);
    let keep = boxes.map(|(_, rect)| *rect).next().unwrap_or(Rect::NOTHING);
    let bar = bar.rect;
    let mut open = !ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let height = commands.len() as f32 * CONTROL_HEIGHT;
    let left = left.min(bar.right() - WIDTH - 4.0);
    let rim = menu_rim(&ctx.debug_painter(), look);
    let size = vec2(WIDTH, height + 2.0 * rim);
    let rect = Rect::from_min_size(pos2(left, bar.bottom()), size);
    Area::new(Id::unique("window menu"))
        .order(Order::Tooltip)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            ui.allocate_exact_size(rect.size(), Sense::hover());
            let painter = ui.painter();
            let rows = menu_panel(painter, rect);
            let mut top = rows.top();
            for (label, name, command) in commands {
                let row = Rect::from_x_y_ranges(rows.x_range(), top..=top + CONTROL_HEIGHT);
                top += CONTROL_HEIGHT;
                let response = ui.interact(row, ui.scope_id().with(label), Sense::CLICK);
                response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, name));
                let ink = menu_row(ui.painter(), row, response.hovered());
                let words = menu_text(ui, label, ink, f32::INFINITY);
                let at = row.left_center() + vec2(10.0, -words.size().y / 2.0);
                galley(ui.painter(), at, words);
                if response.clicked() {
                    ctx.send_viewport_cmd(command);
                    open = false;
                }
            }
        });
    let elsewhere = ctx.input(|i| {
        let pos = i.pointer.interact_pos();
        i.pointer.any_pressed() && !pos.is_some_and(|pos| rect.contains(pos) || keep.contains(pos))
    });
    open && (opened || !elsewhere)
}

fn resize_edges(ctx: &Context, window: Rect) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    if ctx.dragged_id().is_some() {
        return;
    }
    let Some(direction) = edge_at(window, pos) else {
        return;
    };
    ctx.set_cursor_icon(match direction {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

fn edge_at(window: Rect, pos: Pos2) -> Option<ResizeDirection> {
    if !window.contains(pos) || window.shrink(GRIP).contains(pos) {
        return None;
    }
    // At one edge already: the others count from further away, as corners.
    let north = pos.y < window.top() + CORNER;
    let south = pos.y > window.bottom() - CORNER;
    let west = pos.x < window.left() + CORNER;
    let east = pos.x > window.right() - CORNER;
    match (north, south, west, east) {
        (true, _, true, _) => Some(ResizeDirection::NorthWest),
        (true, _, _, true) => Some(ResizeDirection::NorthEast),
        (_, true, true, _) => Some(ResizeDirection::SouthWest),
        (_, true, _, true) => Some(ResizeDirection::SouthEast),
        (true, ..) => Some(ResizeDirection::North),
        (_, true, ..) => Some(ResizeDirection::South),
        (_, _, true, _) => Some(ResizeDirection::West),
        (_, _, _, true) => Some(ResizeDirection::East),
        _ => None,
    }
}
