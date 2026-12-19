//! A button that shows the current choice and opens the list of all choices.

use std::sync::Arc;

use eframe::egui::emath::GuiRounding;
use eframe::egui::{
    Area, Color32, Event, FocusDirection, Galley, Id, Key, Order, Rect, Response, Role, ScrollArea,
    Sense, Ui, WidgetInfo,
    containers::scroll_area::{DragScroll, ScrollBarVisibility, ScrollSource},
    pos2, vec2,
};

use super::buttons::{self, ARROW_ROOM, State};
use super::theme::{self, CONTROL_HEIGHT, Desktop};
use super::widgets::{
    control, cut, fill, focus_outline, galley, line_width, menu_panel, menu_rim, menu_row,
    menu_text, outline, place, plain_line, snap,
};

const PADDING: f32 = 10.0;

/// The width that holds every one of `labels`.
pub fn width<'a>(ui: &Ui, labels: impl Iterator<Item = &'a str>) -> f32 {
    let widest = labels
        .map(|label| label_width(ui, label))
        .fold(0.0, f32::max);
    widest + ARROW_ROOM + 2.0 * PADDING
}

fn label_width(ui: &Ui, label: &str) -> f32 {
    let galley = menu_text(ui, label, Color32::PLACEHOLDER, f32::INFINITY);
    galley.size().x.ceil()
}

/// One row of a menu.
pub struct Choice {
    pub label: String,
    /// Shown small after the label. It loses its beginning when there is no room.
    pub detail: String,
    /// Names the row for assistive technology, where its label alone says little.
    pub name: String,
    /// Whether the row does something, rather than being a value to choose. Such rows
    /// stand at the end, set apart from the others.
    pub command: bool,
}

pub struct Menu {
    pub button: Response,
    /// The row that was picked.
    pub picked: Option<usize>,
}

/// Shows a menu of fixed values and returns the one that was chosen.
pub fn option_menu<T: Copy + PartialEq>(
    ui: &mut Ui,
    rect: Rect,
    name: &str,
    options: &[T],
    selected: T,
    label: impl Fn(T) -> &'static str,
    choice_name: impl Fn(T) -> String,
) -> Option<T> {
    let choices: Vec<_> = options
        .iter()
        .map(|option| Choice {
            label: label(*option).to_owned(),
            detail: String::new(),
            name: choice_name(*option),
            command: false,
        })
        .collect();
    let selected = options.iter().position(|option| *option == selected)?;
    let picked = menu(ui, rect, name, &choices, selected).picked;
    picked.map(|index| options[index])
}

/// Shows a menu whose button tells the label of the `selected` row.
pub fn menu(ui: &mut Ui, rect: Rect, name: &str, choices: &[Choice], selected: usize) -> Menu {
    let look = theme::of(ui.ctx());
    let button = control(ui, rect, name, true);
    button.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::ComboBox, true, name);
        info.current_text_value = Some(choices[selected].label.clone());
        info
    });
    let painter = ui.painter();
    let face = buttons::menu_face(painter, rect, State::of(&button, true));
    let free = rect.with_max_x(rect.right() - ARROW_ROOM);
    let room = free.width() - 2.0 * PADDING;
    let label = menu_text(ui, &choices[selected].label, face.ink, room);
    // Motif centres the value.
    let slack = match look.desktop {
        Desktop::Indigo | Desktop::Motif => (room - label.size().x) / 2.0,
        _ => 0.0,
    };
    let left = free.left_center() + vec2(PADDING + slack, 0.0) + face.shift;
    galley(painter, left - vec2(0.0, label.size().y / 2.0), label);

    let open_id = button.id.with("open");
    let row_id = |index: usize| button.id.with(("row", index));
    let mut open = ui.data(|data| data.get_temp::<bool>(open_id).unwrap_or(false));
    if button.clicked() {
        open = !open;
        ui.memory_mut(|memory| {
            if !open {
                memory.request_focus(button.id);
            } else if let Some(focused) = memory.focused() {
                // Free for the list to take, also from outside the menu.
                memory.surrender_focus(focused);
            }
        });
    } else if open {
        open = !dismissed(ui, &button, choices, &row_id);
    }
    let mut picked = None;
    if open {
        picked = list(ui, rect, choices, selected, &row_id);
        if picked.is_some() {
            open = false;
            button.request_focus();
        }
    }
    ui.data_mut(|data| data.insert_temp(open_id, open));
    Menu { button, picked }
}

/// Whether the open list is to close without a choice, because the user pressed
/// Escape, pressed the pointer elsewhere or took the keyboard focus elsewhere.
fn dismissed(
    ui: &Ui,
    button: &Response,
    choices: &[Choice],
    row_id: &impl Fn(usize) -> Id,
) -> bool {
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        button.request_focus();
        return true;
    }
    let list = list_rect(ui, button.rect, choices);
    let pressed_elsewhere = ui.input(|i| {
        let pos = i.pointer.interact_pos();
        i.pointer.any_pressed()
            && !pos.is_some_and(|pos| list.contains(pos) || button.rect.contains(pos))
    });
    let focus = ui.memory(|memory| memory.focused());
    let focus_elsewhere =
        focus.is_some_and(|id| id != button.id && !(0..choices.len()).any(|row| row_id(row) == id));
    pressed_elsewhere || focus_elsewhere
}

/// From the outside of the list to its rows.
fn inset(ui: &Ui) -> f32 {
    menu_rim(ui.painter(), theme::of(ui.ctx()))
}

/// The height that sets the commands apart from the rows above them.
const GAP: f32 = 8.0;
/// The widest a list gets for its details.
const WIDEST: f32 = 440.0;

/// The height of all rows together.
fn rows_height(choices: &[Choice]) -> f32 {
    let gap = if first_command(choices).is_some() {
        GAP
    } else {
        0.0
    };
    choices.len() as f32 * CONTROL_HEIGHT + gap
}

/// The place of the list, which ends with the window where that is too low for all rows.
fn list_rect(ui: &Ui, button: Rect, choices: &[Choice]) -> Rect {
    let button = snap(ui.painter(), button);
    let rims = 2.0 * inset(ui);
    let room = ui.ctx().content_rect().bottom() - button.bottom();
    let height = (rows_height(choices) + rims).min(room.max(CONTROL_HEIGHT + rims));
    let widest = choices
        .iter()
        .map(|choice| {
            let label = label_width(ui, &choice.label) + 2.0 * PADDING;
            if choice.detail.is_empty() {
                return label + rims;
            }
            let detail = wrapped_detail(ui, &choice.detail, f32::INFINITY).size().x;
            label + detail.ceil() + PADDING
        })
        .fold(0.0, f32::max);
    let width = widest.min(WIDEST).max(button.width());
    let list = Rect::from_min_size(button.left_bottom(), vec2(width, height));
    let padding = theme::of(ui.ctx()).window_padding;
    if list.right() <= ui.ctx().content_rect().right() - padding {
        return list;
    }
    // At the right end of the toolbar it grows to the left.
    let left = button.right() - width;
    snap(ui.painter(), list.translate(vec2(left - list.left(), 0.0)))
}

/// The first command below other rows.
fn first_command(choices: &[Choice]) -> Option<usize> {
    let first = choices.iter().position(|choice| choice.command);
    first.filter(|index| *index > 0)
}

fn wrapped_detail(ui: &Ui, detail: &str, width: f32) -> Arc<Galley> {
    let look = theme::of(ui.ctx());
    cut(ui, detail, look.meta(), Color32::PLACEHOLDER, width)
}

/// Lays out a folder in `width`, leaving out its first parts when it is too long.
fn fitted_detail(ui: &Ui, detail: &str, width: f32) -> Arc<Galley> {
    let full = wrapped_detail(ui, detail, f32::INFINITY);
    if full.size().x <= width {
        return full;
    }
    let cuts = detail.match_indices('/').skip(1);
    cuts.map(|(at, _)| wrapped_detail(ui, &format!("…{}", &detail[at..]), f32::INFINITY))
        .find(|galley| galley.size().x <= width)
        .unwrap_or_else(|| wrapped_detail(ui, detail, width))
}

fn list(
    ui: &Ui,
    button: Rect,
    choices: &[Choice],
    selected: usize,
    row_id: &impl Fn(usize) -> Id,
) -> Option<usize> {
    arrow_keys(ui, choices.len(), row_id);
    let inset = inset(ui);
    let rect = list_rect(ui, button, choices);
    let mut picked = None;
    let area = Area::new(row_id(usize::MAX))
        .order(Order::Foreground)
        .fixed_pos(rect.min);
    area.show(ui.ctx(), |ui| {
        ui.allocate_exact_size(rect.size(), Sense::hover());
        menu_panel(ui.painter(), rect);
        // The wheel and the focus reach the rows that have no room.
        let rows = ScrollArea::vertical()
            .id_salt(row_id(usize::MAX))
            .auto_shrink(false)
            .animated(false)
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
            .scroll_source(ScrollSource {
                scroll_bar: false,
                drag: DragScroll::Never,
                mouse_wheel: true,
            });
        place(ui, rect.shrink(inset), |ui| {
            rows.show(ui, |ui| {
                picked = show_rows(ui, inset, choices, selected, row_id);
            })
        });
    });
    picked
}

/// Shows the rows of an open list and returns the one that was clicked.
fn show_rows(
    ui: &mut Ui,
    inset: f32,
    choices: &[Choice],
    selected: usize,
    row_id: &impl Fn(usize) -> Id,
) -> Option<usize> {
    let look = theme::of(ui.ctx());
    let commands = first_command(choices);
    let mut picked = None;
    let mut current = Rect::NOTHING;
    let size = vec2(ui.available_width(), rows_height(choices));
    let (all, _) = ui.allocate_exact_size(size, Sense::hover());
    let (left, right) = (all.left(), all.right());
    let mut top = all.top();
    for (index, choice) in choices.iter().enumerate() {
        if commands == Some(index) {
            let edge = line_width(ui.painter(), 1.0);
            let line = Rect::from_min_max(pos2(left, top), pos2(right, top + GAP));
            let line = snap(ui.painter(), line.shrink2(vec2(0.0, GAP / 2.0 - 1.0)));
            let dark = line.with_max_y(line.top() + edge);
            let older = matches!(look.desktop, Desktop::Windows3 | Desktop::Macintosh);
            if let Some(color) = plain_line(look).filter(|_| !older) {
                fill(ui.painter(), dark, color);
            } else {
                fill(ui.painter(), dark, look.dark_edge);
                let below = dark.translate(vec2(0.0, edge));
                fill(ui.painter(), below, look.light_edge);
            }
            top += GAP;
        }
        let row = Rect::from_min_max(pos2(left, top), pos2(right, top + CONTROL_HEIGHT));
        top += CONTROL_HEIGHT;
        let on = index == selected;
        if on {
            current = row;
        }
        let response = ui.interact(row, row_id(index), Sense::click());
        response.widget_info(|| {
            if choice.command {
                WidgetInfo::labeled(Role::MenuItem, true, choice.name.as_str())
            } else {
                WidgetInfo::selected(Role::MenuItemRadio, true, on, choice.name.as_str())
            }
        });
        let ink = menu_row(ui.painter(), row, on);
        if response.hovered() {
            outline(ui.painter(), row, look.line, look.active);
        }
        if response.gained_focus() {
            response.scroll_to_me(None);
        }
        if response.has_focus() {
            // It stays visible on top of a selection.
            let color = if ink == look.ink { look.active } else { ink };
            focus_outline(ui.painter(), row, 0.0, look.line, color);
        }
        row_text(ui, row, inset, choice, ink);
        if response.clicked() {
            picked = Some(index);
        }
    }
    // A list that has just opened cannot take the focus until it has been laid out.
    if picked.is_none() && ui.memory(|memory| memory.focused().is_none()) {
        ui.memory_mut(|memory| memory.request_focus(row_id(selected)));
        ui.scroll_to_rect(current, None);
        ui.ctx().request_repaint();
    }
    picked
}

/// Paints the label of a row with its detail after it.
fn row_text(ui: &Ui, row: Rect, inset: f32, choice: &Choice, ink: Color32) {
    let room = row.width() - 2.0 * (PADDING - inset);
    // A long name leaves some of the room to its detail.
    let share = if choice.detail.is_empty() { 1.0 } else { 0.6 };
    let label = menu_text(ui, &choice.label, ink, room * share);
    let left = row.left() + PADDING - inset;
    let detail_left = left + label.size().x + PADDING;
    let top = |height: f32| row.center().y - height / 2.0;
    galley(ui.painter(), pos2(left, top(label.size().y)), label);
    if !choice.detail.is_empty() {
        let detail = fitted_detail(
            ui,
            &choice.detail,
            row.right() - PADDING + inset - detail_left,
        );
        let min = pos2(detail_left, top(detail.size().y)).round_to_pixels(ui.pixels_per_point());
        ui.painter().galley(min, detail, ink);
    }
}

/// Moves the focus between the rows, and no further than the first and the last.
///
/// This runs once a frame and before the rows, because a row that sees the keys
/// itself can see them again as the row that the focus moved to.
fn arrow_keys(ui: &Ui, rows: usize, row_id: &impl Fn(usize) -> Id) {
    let focused = ui.memory(|memory| memory.focused());
    let Some(index) = (0..rows).find(|row| focused == Some(row_id(*row))) else {
        return;
    };
    let mut next = index;
    let mut moved = false;
    ui.input(|i| {
        for event in &i.events {
            let Event::Key {
                key, pressed: true, ..
            } = event
            else {
                continue;
            };
            match key {
                Key::ArrowDown => next = (next + 1).min(rows - 1),
                Key::ArrowUp => next = next.saturating_sub(1),
                _ => continue,
            }
            moved = true;
        }
    });
    if moved {
        ui.memory_mut(|memory| {
            // egui would otherwise move the focus by one more widget.
            memory.move_focus(FocusDirection::None);
            memory.request_focus(row_id(next));
        });
    }
}
