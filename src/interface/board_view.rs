//! The toolbar, the notices and the three columns of cards with drag and drop.

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};
use eframe::egui::{
    Align2, Color32, Context, Id, Key, LayerId, Order, Painter, Pos2, Rect, Role, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, pos2, text::CCursorRange, text_edit::TextEditState, vec2,
};

use crate::board::{BoardLogic, Card, CardId, Column, DamageReport, PriorityFilter};

use super::chooser::Purpose;
use super::option_menu::{self, Choice, option_menu};
use super::scroller;
use super::theme::{self, CONTROL_HEIGHT, Theme};
use super::theme_mode::{Appearance, ThemeChoice, ThemeMode};
use super::widgets::{
    self, button, button_width, face, fill, focus_outline, inside, label, line_width, outline,
    paint_label, snap, text_field, toolbar_button, wrapped,
};

/// Above and below the controls in the toolbar.
const TOOLBAR_PADDING: f32 = 8.0;
const HEADER_HEIGHT: f32 = 24.0;
/// Between the header of a column and its list.
const HEADER_GAP: f32 = 2.0;
const OVERDUE_BAR: f32 = 4.0;
const TITLE_ROWS: usize = 3;
const DESCRIPTION_ROWS: usize = 2;
const LINE_GAP: f32 = 4.0;
/// While dragging this close to the end of a column, the column scrolls.
const SCROLL_ZONE: f32 = 28.0;
const SCROLL_SPEED: f32 = 360.0;
const DRAG_OPACITY: f32 = 0.8;

/// What the user asked for that is not done on the board itself.
pub enum ViewAction {
    NewCard,
    OpenCard(CardId),
    ChooseTheme(ThemeChoice),
    SwitchProject(ProjectSwitch),
}

/// A way to make another project the current one.
#[derive(Clone, Debug)]
pub enum ProjectSwitch {
    Open(PathBuf),
    Create(PathBuf),
    /// Asks the user for the file first.
    Choose(Purpose),
}

/// Where keyboard focus should go once the widget can take it.
#[derive(Clone)]
pub enum FocusTarget {
    NewCard,
    Card(CardId),
    ProjectMenu,
}

#[derive(Default)]
pub struct BoardView {
    drag: Option<Drag>,
    focus: Option<FocusTarget>,
    damage_dismissed: bool,
    /// The number of the save failure whose notice was dismissed.
    failure_dismissed: u32,
    /// The same for an attempt to open or create a project.
    project_failure_dismissed: u32,
}

struct Drag {
    card: CardId,
    /// From the top left of the card to the pointer.
    grab: Vec2,
    width: f32,
}

struct DropTarget {
    column: Column,
    before: Option<CardId>,
}

impl BoardView {
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub fn focus(&mut self, target: FocusTarget) {
        self.focus = Some(target);
    }

    /// Starts afresh on the board of another project.
    pub fn project_changed(&mut self, ctx: &Context) {
        self.cancel_drag();
        ctx.stop_dragging();
        self.damage_dismissed = false;
        for column in Column::ALL {
            scroller::scroll_to_top(ctx, pane_id(column));
        }
        self.focus(FocusTarget::ProjectMenu);
    }

    pub fn focus_search(ctx: &Context, logic: &BoardLogic) {
        let id = search_id();
        let mut state = TextEditState::load(ctx, id).unwrap_or_default();
        let all = CCursorRange::select_all_str(&logic.filter().search);
        state.cursor.set_char_range(Some(all));
        state.store(ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        logic: &mut BoardLogic,
        choice: ThemeChoice,
    ) -> Option<ViewAction> {
        let look = theme::of(ui.ctx());
        fill(ui.painter(), rect, look.panel);
        let bar_height = CONTROL_HEIGHT + 2.0 * TOOLBAR_PADDING;
        let (bar, below) = rect.split_top_bottom_at_y(rect.top() + bar_height);
        let below = snap(ui.painter(), below);
        let thick = line_width(ui.painter(), look.groove);
        let (line, below) = below.split_top_bottom_at_y(below.top() + thick);
        widgets::groove(ui.painter(), line);
        let toolbar = bar.shrink2(vec2(look.window_padding, TOOLBAR_PADDING));
        let mut action = self.toolbar(ui, toolbar, logic, choice);
        let area = below.shrink(look.window_padding);
        let top = self.notices(ui, area, area.top(), logic);
        let columns = Rect::from_min_max(pos2(area.left(), top), area.max);
        if let Some(opened) = self.columns(ui, columns, logic) {
            action = Some(opened);
        }
        action
    }

    fn toolbar(
        &mut self,
        ui: &mut Ui,
        bar: Rect,
        logic: &mut BoardLogic,
        choice: ThemeChoice,
    ) -> Option<ViewAction> {
        const GAP: f32 = 6.0;
        /// Sets the project and theme menus apart from the controls of the board.
        const WIDE_GAP: f32 = 16.0;
        /// The part of the room beside the other controls that a long name may take.
        const PROJECT_SHARE: f32 = 0.42;
        /// The part that a name may take as long as the search box keeps `SEARCH_ROOM`.
        const MOST_PROJECT_SHARE: f32 = 0.5;
        const SEARCH_ROOM: f32 = 96.0;
        let width = |ui: &Ui, text: &str| button_width(ui, text);
        let sized = |left: f32, width: f32| {
            Rect::from_min_size(pos2(left, bar.top()), vec2(width, CONTROL_HEIGHT))
        };
        // Only as wide as the current name, which leaves more room for the project.
        let theme_width = option_menu::width(ui, [choice.theme.name()].into_iter());
        let theme = sized(bar.right() - theme_width, theme_width);
        let appearances = Appearance::ALL.into_iter().map(Appearance::name);
        let appearance_width = option_menu::width(ui, appearances);
        let appearance = sized(theme.left() - GAP - appearance_width, appearance_width);
        // The place of Clear filters is kept, so nothing shifts when it appears.
        let clear_width = width(ui, "Clear filters");
        let clear = sized(appearance.left() - WIDE_GAP - clear_width, clear_width);
        let redo_width = width(ui, "Redo");
        let redo = sized(clear.left() - GAP - redo_width, redo_width);
        let undo_width = width(ui, "Undo");
        let undo = sized(redo.left() - GAP - undo_width, undo_width);
        let labels = PriorityFilter::ALL.into_iter().map(PriorityFilter::label);
        let filter_width = option_menu::width(ui, labels);
        let filter = sized(undo.left() - GAP - filter_width, filter_width);
        let new_card_width = width(ui, "New card");
        let room = filter.left() - GAP - bar.left() - WIDE_GAP - new_card_width - GAP;
        let name = logic.project().name();
        let project_width = option_menu::width(ui, [name.as_str()].into_iter());
        let most = (room - SEARCH_ROOM).min(room * MOST_PROJECT_SHARE);
        let most = most.max(room * PROJECT_SHARE);
        let project = sized(bar.left(), project_width.min(most).floor());
        let new_card = sized(project.right() + WIDE_GAP, new_card_width);
        let search_left = new_card.right() + GAP;
        let search = sized(search_left, filter.left() - GAP - search_left);

        let mut action = self
            .project_menu(ui, project, logic)
            .map(ViewAction::SwitchProject);
        let response = toolbar_button(ui, new_card, "New card", true);
        if response.clicked() {
            action = Some(ViewAction::NewCard);
        }
        if matches!(self.focus, Some(FocusTarget::NewCard)) {
            self.take_focus(&response);
        }

        let mut text = logic.filter().search.clone();
        let hint = "Search titles and descriptions";
        if text_field(ui, search, search_id(), &mut text, hint, "Search").changed() {
            logic.set_search(text);
        }
        if let Some(priority) = option_menu(
            ui,
            filter,
            "Priority filter",
            &PriorityFilter::ALL,
            logic.filter().priority,
            PriorityFilter::label,
            |priority| format!("Show {} priorities", priority.label()),
        ) {
            logic.set_priority_filter(priority);
        }
        if toolbar_button(ui, undo, "Undo", logic.can_undo()).clicked() {
            logic.undo();
        }
        if toolbar_button(ui, redo, "Redo", logic.can_redo()).clicked() {
            logic.redo();
        }
        if logic.filter().is_active() && toolbar_button(ui, clear, "Clear filters", true).clicked()
        {
            logic.clear_filter();
        }
        if let Some(appearance) = option_menu(
            ui,
            appearance,
            "Appearance",
            &Appearance::ALL,
            choice.appearance,
            Appearance::name,
            |appearance| format!("{} appearance", appearance.name()),
        ) {
            let choice = ThemeChoice {
                appearance,
                ..choice
            };
            action = Some(ViewAction::ChooseTheme(choice));
        }
        if let Some(theme) = option_menu(
            ui,
            theme,
            "Theme",
            &ThemeMode::ALL,
            choice.theme,
            ThemeMode::name,
            |theme| format!("{} theme", theme.name()),
        ) {
            action = Some(ViewAction::ChooseTheme(ThemeChoice { theme, ..choice }));
        }
        action
    }

    fn project_menu(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        logic: &BoardLogic,
    ) -> Option<ProjectSwitch> {
        // The current project is always the first of them.
        let projects = logic.recent_projects();
        let mut choices: Vec<_> = projects
            .iter()
            .map(|project| {
                let (label, detail) = (project.name(), short_folder(project.folder()));
                let name = format!("{label} in {detail}");
                Choice {
                    label,
                    detail,
                    name,
                    command: false,
                }
            })
            .collect();
        let commands = [("Open…", Purpose::Open), ("New project…", Purpose::Create)];
        choices.extend(commands.map(|(label, _)| Choice {
            label: label.to_owned(),
            detail: String::new(),
            name: label.to_owned(),
            command: true,
        }));
        let menu = option_menu::menu(ui, rect, "Project", &choices, 0);
        if matches!(self.focus, Some(FocusTarget::ProjectMenu)) {
            self.take_focus(&menu.button);
        }
        match menu.picked? {
            0 => None,
            index => Some(match projects.get(index) {
                Some(project) => ProjectSwitch::Open(project.path().to_owned()),
                None => ProjectSwitch::Choose(commands[index - projects.len()].1),
            }),
        }
    }

    /// Shows the open notices from `top` down and returns where the columns begin.
    fn notices(&mut self, ui: &mut Ui, area: Rect, mut top: f32, logic: &BoardLogic) -> f32 {
        if let Some(damage) = logic.damage().filter(|_| !self.damage_dismissed) {
            let text = match damage {
                DamageReport::CopyKept { file, copy } => format!(
                    "The project file {} could not be read. The board is empty, and the damaged \
                     file was copied to {}.",
                    file.display(),
                    copy.display()
                ),
                DamageReport::CopyFailed { file, error } => format!(
                    "The project file {} could not be read or copied ({error}). The board is \
                     empty. The damaged file was kept untouched, and changes will not be saved.",
                    file.display()
                ),
            };
            if notice(ui, area, &mut top, "damage", &text) {
                self.damage_dismissed = true;
            }
        }
        let dismissed = self.project_failure_dismissed;
        if let Some(failure) = logic.project_failure().filter(|f| f.number != dismissed) {
            let text = format!(
                "The project file {} could not be {}: {}.",
                failure.file.display(),
                if failure.creating {
                    "created"
                } else {
                    "opened"
                },
                failure.error
            );
            if notice(ui, area, &mut top, "project", &text) {
                self.project_failure_dismissed = failure.number;
            }
        }
        let dismissed = self.failure_dismissed;
        if let Some(failure) = logic.save_failure().filter(|f| f.number != dismissed) {
            let text = format!(
                "The board could not be saved to {}: {}. The next change tries again.",
                failure.file.display(),
                failure.error
            );
            if notice(ui, area, &mut top, "failure", &text) {
                self.failure_dismissed = failure.number;
            }
        }
        top
    }

    fn columns(&mut self, ui: &mut Ui, area: Rect, logic: &mut BoardLogic) -> Option<ViewAction> {
        let look = theme::of(ui.ctx());
        // A press that ended without a release here, such as in another window.
        let (down, released, pointer) = ui.input(|i| {
            let pointer = &i.pointer;
            (
                pointer.primary_down(),
                pointer.primary_released(),
                pointer.interact_pos(),
            )
        });
        if !down && !released {
            self.drag = None;
        }

        let today = Local::now().date_naive();
        let no_matches = logic.no_matches();
        let width = ((area.width() - 2.0 * look.column_gap) / 3.0).floor();
        let mut action = None;
        let mut target = None;
        for (i, column) in Column::ALL.into_iter().enumerate() {
            let left = area.left() + i as f32 * (width + look.column_gap);
            let right = if i == 2 { area.right() } else { left + width };
            let well = Rect::from_min_max(pos2(left, area.top()), pos2(right, area.bottom()));
            let over = pointer.filter(|pos| self.drag.is_some() && well.contains(*pos));
            let shown = self.column(ui, well, column, logic, today, over);
            action = action.or(shown.0);
            target = target.or(shown.1);
        }

        let body = area.with_min_y(area.top() + HEADER_HEIGHT + HEADER_GAP);
        if no_matches {
            self.no_matches(ui, body, logic);
        } else if logic.board().is_empty() {
            empty_hint(ui, body);
        }

        if let (Some(drag), Some(pos)) = (&self.drag, pointer) {
            // Above everything else.
            let layer = LayerId::new(Order::Tooltip, Id::unique("drag preview"));
            let painter = ui.ctx().layer_painter(layer);
            drag_preview(ui, &painter, drag, pos, logic, today);
        }
        if released
            && let Some(drag) = self.drag.take()
            && let Some(target) = target
        {
            // Both cards were on the board this frame, so the drop cannot be refused.
            let _ = logic.drop_card(&drag.card, target.column, target.before.as_ref());
        }
        action
    }

    fn column(
        &mut self,
        ui: &mut Ui,
        well: Rect,
        column: Column,
        logic: &BoardLogic,
        today: NaiveDate,
        over: Option<Pos2>,
    ) -> (Option<ViewAction>, Option<DropTarget>) {
        let look = theme::of(ui.ctx());
        let header = well.with_max_y(well.top() + HEADER_HEIGHT);
        let body = well.with_min_y(header.bottom() + HEADER_GAP);
        let ink = widgets::header(ui.painter(), header);
        let mut name = header.shrink2(vec2(look.card_padding, 0.0));
        let count = logic.column_count(column).to_string();
        let count_width = widgets::width_of(ui, &count, look.small());
        let count_rect = name.with_min_x(name.right() - count_width);
        if widgets::centred_headers(look) {
            let width = widgets::width_of(ui, column.name(), look.bold());
            name.min.x = header.center().x - width / 2.0;
        }
        label(ui, name, column.name(), look.bold(), ink);
        label(ui, count_rect, &count, look.small(), ink);

        let pane_id = pane_id(column);
        let mut action = None;
        let mut rects: Vec<(CardId, Rect)> = Vec::new();
        let pane = scroller::pane(ui, body, look.list, pane_id, column.name(), |ui| {
            let width = ui.available_width();
            ui.add_space(look.card_gap);
            for card in logic.visible_cards(column) {
                let (rect, opened) = self.card(ui, width, card, column, today);
                if opened {
                    action = Some(ViewAction::OpenCard(card.id.clone()));
                }
                rects.push((card.id.clone(), rect));
                ui.add_space(look.card_gap);
            }
        });

        let target = over.map(|pos| {
            let y = pos.y.clamp(pane.view.top(), pane.view.bottom());
            let gap = rects
                .iter()
                .take_while(|(_, rect)| rect.center().y < y)
                .count();
            let line = match (
                gap.checked_sub(1).map(|above| rects[above].1),
                rects.get(gap),
            ) {
                (_, Some((_, below))) => below.top() - look.card_gap / 2.0,
                (Some(above), None) => above.bottom() + look.card_gap / 2.0,
                (None, None) => pane.view.top() + look.card_gap / 2.0,
            };
            outline(ui.painter(), pane.view, 2.0, look.active);
            insertion_bar(&ui.painter_at(pane.view), pane.view, line);
            if pos.y < pane.view.top() + SCROLL_ZONE {
                autoscroll(ui, pane_id, -1.0);
            } else if pos.y > pane.view.bottom() - SCROLL_ZONE {
                autoscroll(ui, pane_id, 1.0);
            }
            DropTarget {
                column,
                before: rects.get(gap).map(|(id, _)| id.clone()),
            }
        });
        (action, target)
    }

    /// Shows one card and returns its place and whether it was opened.
    fn card(
        &mut self,
        ui: &mut Ui,
        width: f32,
        card: &Card,
        column: Column,
        today: NaiveDate,
    ) -> (Rect, bool) {
        let look = theme::of(ui.ctx());
        let overdue = card.is_overdue(column, today);
        let dragged = self.drag.as_ref().is_some_and(|drag| drag.card == card.id);
        // The place a card is dragged from looks disabled until it is dropped.
        let ink = if dragged { look.faint } else { look.ink };
        let face = CardFace::new(ui, card, overdue, width - 2.0 * look.card_gap, ink);
        let (row, _) = ui.allocate_exact_size(vec2(width, face.size.y), Sense::hover());
        let rect = row.shrink2(vec2(look.card_gap, 0.0));
        let response = ui.interact(rect, card_id(&card.id), Sense::click_and_drag());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, spoken(card, overdue)));

        if matches!(&self.focus, Some(FocusTarget::Card(id)) if *id == card.id) {
            self.take_focus(&response);
        }
        if response.gained_focus() {
            response.scroll_to_me(None);
        }
        if response.drag_started_by(eframe::egui::PointerButton::Primary)
            && let Some(origin) = ui.input(|i| i.pointer.press_origin())
        {
            self.drag = Some(Drag {
                card: card.id.clone(),
                grab: origin - rect.min,
                width: rect.width(),
            });
        }

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let hovered = self.drag.is_none() && response.hovered();
            widgets::face(painter, rect, look.corner, hovered);
            face.paint(painter, rect);
            if self.drag.is_none() && response.has_focus() {
                focus_outline(painter, rect, look.corner, look.line, look.active);
            }
        }
        (rect, response.clicked())
    }

    /// Focuses a widget, asking again until a closing dialog lets go of the focus.
    fn take_focus(&mut self, response: &eframe::egui::Response) {
        if response.has_focus() {
            response.scroll_to_me(None);
            self.focus = None;
        } else {
            response.request_focus();
            response.ctx.request_repaint();
        }
    }

    fn no_matches(&mut self, ui: &mut Ui, body: Rect, logic: &mut BoardLogic) {
        let look = theme::of(ui.ctx());
        let filter = logic.filter();
        let search = filter.search.trim();
        let mut lines = Vec::new();
        if !search.is_empty() {
            lines.push(format!("Search: “{search}”"));
        }
        lines.push(format!("Priority: {}", filter.priority.label()));

        let width = 360.0;
        let text_width = width - 32.0;
        let title = wrapped(
            ui,
            "No cards match",
            look.message(),
            look.ink,
            text_width,
            1,
        );
        let details: Vec<_> = lines
            .iter()
            .map(|line| wrapped(ui, line, look.message(), look.ink, text_width, 3))
            .collect();
        let details_height: f32 = details.iter().map(|line| line.size().y).sum();
        let height = 16.0 + title.size().y + 6.0 + details_height + 12.0 + CONTROL_HEIGHT + 16.0;
        let panel = Rect::from_center_size(body.center().round(), vec2(width, height.ceil()));
        face(ui.painter(), panel, look.corner, false);

        let centred = |size: Vec2, top: f32| pos2(panel.center().x - size.x / 2.0, top);
        let title_at = centred(title.size(), panel.top() + 16.0);
        let mut top = title_at.y + title.size().y + 6.0;
        paint_label(ui, title_at, title);
        for line in details {
            let at = centred(line.size(), top);
            top += line.size().y;
            paint_label(ui, at, line);
        }
        let size = vec2(button_width(ui, "Clear filters"), CONTROL_HEIGHT);
        let at = centred(size, panel.bottom() - 16.0 - size.y).round();
        let clicked = ui
            .push_id("no matches", |ui| {
                button(ui, Rect::from_min_size(at, size), "Clear filters", true).clicked()
            })
            .inner;
        if clicked {
            logic.clear_filter();
        }
    }
}

/// The laid-out contents of a card.
struct CardFace {
    size: Vec2,
    title: std::sync::Arc<eframe::egui::Galley>,
    description: Option<std::sync::Arc<eframe::egui::Galley>>,
    priority: &'static str,
    due: Option<String>,
    overdue: bool,
    ink: Color32,
    meta_height: f32,
    look: &'static Theme,
}

impl CardFace {
    fn new(ui: &Ui, card: &Card, overdue: bool, width: f32, ink: Color32) -> Self {
        let look = theme::of(ui.ctx());
        let text_width = width - 2.0 * look.card_padding;
        let title = wrapped(ui, &card.title, look.bold(), ink, text_width, TITLE_ROWS);
        let description = card
            .description
            .as_ref()
            .map(|text| wrapped(ui, text, look.meta(), ink, text_width, DESCRIPTION_ROWS));
        let meta_height = look.meta_size + 3.0;
        let mut height = 2.0 * look.card_padding + title.size().y + LINE_GAP + meta_height;
        if let Some(description) = &description {
            height += description.size().y + LINE_GAP;
        }
        if overdue {
            height += OVERDUE_BAR;
        }
        Self {
            size: vec2(width, height.ceil()),
            title,
            description,
            priority: card.priority.label(),
            due: card.due_date.map(|due| format!("Due {due}")),
            overdue,
            ink,
            meta_height,
            look,
        }
    }

    fn paint(&self, painter: &Painter, rect: Rect) {
        let look = self.look;
        let mut content = rect.shrink(look.card_padding);
        if self.overdue {
            let face = inside(painter, rect, look.line);
            fill(painter, face.with_max_y(face.top() + OVERDUE_BAR), look.ink);
            content.min.y += OVERDUE_BAR;
        }
        let mut y = content.top();
        widgets::galley(painter, pos2(content.left(), y), self.title.clone());
        y += self.title.size().y + LINE_GAP;
        if let Some(description) = &self.description {
            widgets::galley(painter, pos2(content.left(), y), description.clone());
        }

        let middle = content.bottom() - self.meta_height / 2.0;
        widgets::text(
            painter,
            pos2(content.left(), middle),
            Align2::LEFT_CENTER,
            self.priority,
            look.meta(),
            self.ink,
        );
        let Some(due) = &self.due else {
            return;
        };
        let font = if self.overdue {
            look.meta_bold()
        } else {
            look.meta()
        };
        let right = pos2(content.right(), middle);
        let due = widgets::text(painter, right, Align2::RIGHT_CENTER, due, font, self.ink);
        if self.overdue {
            let tag = painter.layout_no_wrap("Overdue".to_owned(), look.meta(), look.on_ink());
            let size = vec2(tag.size().x.ceil() + 8.0, self.meta_height);
            let min = pos2((due.left() - 6.0 - size.x).round(), middle - size.y / 2.0);
            let tag_rect = Rect::from_min_size(min, size);
            fill(painter, tag_rect, look.ink);
            widgets::galley(painter, tag_rect.center() - tag.size() / 2.0, tag);
        }
    }
}

fn pane_id(column: Column) -> Id {
    Id::unique(("column", column))
}

fn search_id() -> Id {
    Id::unique("search")
}

/// A folder with the home directory written as `~`.
fn short_folder(folder: &Path) -> String {
    let home = std::env::home_dir();
    match home.and_then(|home| folder.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~/{}", rest.display()),
        None => folder.display().to_string(),
    }
}

fn card_id(id: &CardId) -> Id {
    Id::unique(("card", id))
}

fn spoken(card: &Card, overdue: bool) -> String {
    let mut text = format!("{}, {} priority", card.title, card.priority.label());
    if let Some(due) = card.due_date {
        text += &format!(", due {due}");
    }
    if overdue {
        text += ", overdue";
    }
    text
}

fn autoscroll(ui: &Ui, pane: Id, direction: f32) {
    let step = SCROLL_SPEED * ui.input(|i| i.stable_dt.min(0.1));
    scroller::scroll_by(ui, pane, direction * step);
}

/// A solid bar in the gap between two cards. The dragged card passes over it.
fn insertion_bar(painter: &Painter, view: Rect, y: f32) {
    let look = theme::of(painter.ctx());
    let y = y.round();
    let bar = Rect::from_min_max(
        pos2(view.left() + 3.0, y - 2.0),
        pos2(view.right() - 3.0, y + 2.0),
    );
    fill(painter, bar, look.active);
}

fn drag_preview(
    ui: &Ui,
    painter: &Painter,
    drag: &Drag,
    pointer: Pos2,
    logic: &BoardLogic,
    today: NaiveDate,
) {
    let look = theme::of(ui.ctx());
    let Some(card) = logic.board().card(&drag.card) else {
        return;
    };
    let column = logic.board().position(&drag.card).map(|(column, _)| column);
    let overdue = column.is_some_and(|column| card.is_overdue(column, today));
    let face = CardFace::new(ui, card, overdue, drag.width, look.selected_ink);
    let rect = Rect::from_min_size((pointer - drag.grab).round(), face.size);
    // The look of a selected row, through which the insertion bar stays visible.
    let surface = look.selection.gamma_multiply(DRAG_OPACITY);
    painter.rect_filled(snap(painter, rect), look.corner, surface);
    painter.rect_stroke(
        snap(painter, rect),
        look.corner,
        Stroke::new(line_width(painter, look.line), look.outline),
        StrokeKind::Inside,
    );
    face.paint(painter, rect);
    ui.ctx().set_cursor_icon(eframe::egui::CursorIcon::Grabbing);
}

/// Shows one notice, moves `top` below it and returns whether it was dismissed.
fn notice(ui: &mut Ui, area: Rect, top: &mut f32, id: &str, text: &str) -> bool {
    const PADDING: f32 = 8.0;
    let look = theme::of(ui.ctx());
    let button_size = vec2(button_width(ui, "Dismiss"), CONTROL_HEIGHT);
    let width = area.width() - button_size.x - 3.0 * PADDING;
    let galley = wrapped(ui, text, look.small(), look.ink, width, 4);
    let height = galley.size().y.max(CONTROL_HEIGHT) + 2.0 * PADDING;
    let rect = Rect::from_min_size(pos2(area.left(), *top), vec2(area.width(), height.ceil()));
    *top = rect.bottom() + look.column_gap;
    if let Some(color) = look.shadow {
        let offset = vec2(1.0, 1.0) * line_width(ui.painter(), look.shadow_width());
        fill(
            ui.painter(),
            snap(ui.painter(), rect).translate(offset),
            color,
        );
    }
    face(ui.painter(), rect, look.corner, false);
    let text_top = rect.center().y - galley.size().y / 2.0;
    paint_label(ui, pos2(rect.left() + PADDING, text_top), galley);
    let button_center = pos2(
        rect.right() - PADDING - button_size.x / 2.0,
        rect.center().y,
    );
    let dismiss = Rect::from_center_size(button_center, button_size);
    ui.push_id(id, |ui| button(ui, dismiss, "Dismiss", true).clicked())
        .inner
}

fn empty_hint(ui: &mut Ui, body: Rect) {
    let look = theme::of(ui.ctx());
    let text = "Create the first card with New card or Ctrl+N.";
    let galley = wrapped(ui, text, look.message(), look.ink, 400.0, 2);
    let panel = Rect::from_center_size(body.center().round(), galley.size() + vec2(32.0, 24.0));
    face(ui.painter(), panel, look.corner, false);
    paint_label(ui, panel.center() - galley.size() / 2.0, galley);
}

/// Cancels a drag when Escape is pressed. Returns whether there was one.
pub fn escape_drag(ctx: &Context, view: &mut BoardView) -> bool {
    let escaped = view.is_dragging() && ctx.input(|i| i.key_pressed(Key::Escape));
    if escaped {
        view.cancel_drag();
        ctx.stop_dragging();
    }
    escaped
}
