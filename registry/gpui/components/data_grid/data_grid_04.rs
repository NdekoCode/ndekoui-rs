use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::{CircleAlertIcon, UndoIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;

use super::parts::cells::{grid_card_look, head_look, hint_look, toolbar_look};
use super::parts::orders::{amount_text, grouped_digits};

const FIELDS: [&str; 5] = ["Item", "Code", "On hand", "Reorder at", "Unit cost"];

const LAST_FIELD: usize = FIELDS.len() - 1;

fn cell_look() -> Look {
    Look::new()
        .hairline_b()
        .hairline_r()
        .border_color(theme().border)
        .relative()
        .h_9()
        .cursor_crosshair()
        .truncate()
        .px_3()
        .text_size(px(13.0))
        .select_none()
        .last(|look| look.border_r_0())
}

fn active_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.05))
        .group_focus_within("grid", |look| look.inset_ring(px(2.0), theme().primary))
}

fn editor_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().foreground)
        .absolute()
        .inset_0()
        .z(10)
        .w_full()
        .px_3()
        .text_base()
        .line_height(rems(1.5))
        .inset_ring(px(2.0), theme().primary)
        .when_data("aria-invalid", |look| {
            look.inset_ring_color(theme().destructive)
        })
        .md(|look| look.text_size(px(13.0)))
}

type Record = [String; 5];

fn record(item: &str, code: &str, on_hand: u32, reorder_at: u32, unit_cost: u32) -> Record {
    [
        item.to_string(),
        code.to_string(),
        on_hand.to_string(),
        reorder_at.to_string(),
        unit_cost.to_string(),
    ]
}

fn first_records() -> Vec<Record> {
    vec![
        record("Rye flour, 25 kg", "FL-204", 48, 20, 31),
        record("Spelt flour, 25 kg", "FL-211", 12, 15, 44),
        record("Sea salt, 10 kg", "SA-018", 63, 25, 12),
        record("Dried yeast, 5 kg", "YE-090", 9, 12, 27),
        record("Poppy seed, 5 kg", "SE-142", 21, 10, 19),
        record("Barley malt, 10 l", "MA-077", 17, 8, 36),
    ]
}

fn is_number_field(field: usize) -> bool {
    field >= 2
}

fn align_look_of(field: usize) -> Look {
    if is_number_field(field) {
        return Look::new().text_right().tabular();
    }
    Look::new().text_left()
}

/// The width belongs to the column: the first one is wider, the others share the rest.
fn head_width_of(field: usize) -> Look {
    let is_first = field == 0;
    if is_first {
        return Look::new().w(rems(11.0));
    }
    Look::new()
}

fn shown_text_of(field: usize, text: &str) -> String {
    let number = text.parse::<u32>().ok();
    match (field, number) {
        (4, Some(number)) => amount_text(number),
        (2 | 3, Some(number)) => grouped_digits(number),
        _ => text.to_string(),
    }
}

fn problem_of(field: usize, text: &str) -> Option<&'static str> {
    if text.is_empty() {
        return Some("This cell needs a value");
    }
    let is_whole = text.parse::<u32>().is_ok();
    let needs_number = is_number_field(field);
    if needs_number && !is_whole {
        return Some("Enter a whole number, like 24");
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    row: usize,
    field: usize,
}

#[derive(Clone, Debug, PartialEq)]
struct Change {
    place: Place,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Sheet {
    records: Vec<Record>,
    active: Place,
    draft: Option<String>,
    problem: Option<&'static str>,
    changes: Vec<Change>,
}

impl Sheet {
    fn new() -> Self {
        Self {
            records: first_records(),
            active: Place { row: 0, field: 2 },
            draft: None,
            problem: None,
            changes: Vec::new(),
        }
    }

    fn text_at(&self, place: Place) -> String {
        self.records[place.row][place.field].clone()
    }

    fn is_editing(&self) -> bool {
        self.draft.is_some()
    }

    fn is_editing_at(&self, place: Place) -> bool {
        self.is_editing() && self.active == place
    }

    fn is_low(&self, row: usize) -> bool {
        let number_at = |field: usize| self.records[row][field].parse::<u32>().unwrap_or_default();
        number_at(2) <= number_at(3)
    }

    fn move_by(&mut self, rows: isize, fields: isize) {
        let last_row = self.records.len() - 1;
        let row = self.active.row.saturating_add_signed(rows);
        let field = self.active.field.saturating_add_signed(fields);
        self.active = Place {
            row: row.min(last_row),
            field: field.min(LAST_FIELD),
        };
    }

    fn step(&mut self, is_back: bool) -> bool {
        let count = FIELDS.len();
        let position = self.active.row * count + self.active.field;
        let last = self.records.len() * count - 1;
        let leaves_before = is_back && position == 0;
        let leaves_after = !is_back && position == last;
        let is_leaving = leaves_before || leaves_after;
        if is_leaving {
            return false;
        }
        let mut next = position + 1;
        if is_back {
            next = position - 1;
        }
        self.active = Place {
            row: next / count,
            field: next % count,
        };
        true
    }

    fn select(&mut self, place: Place) {
        if self.active == place {
            return;
        }
        if self.commit() {
            self.active = place;
        }
    }

    fn edit(&mut self) {
        self.draft = Some(self.text_at(self.active));
        self.problem = None;
    }

    fn edit_with(&mut self, text: &str) {
        self.draft = Some(text.to_string());
        self.problem = None;
    }

    fn type_text(&mut self, text: String) {
        self.draft = Some(text);
        self.problem = None;
    }

    fn cancel(&mut self) {
        self.draft = None;
        self.problem = None;
    }

    fn commit(&mut self) -> bool {
        let Some(draft) = self.draft.clone() else {
            return true;
        };
        let text = draft.trim().to_string();
        self.problem = problem_of(self.active.field, &text);
        if self.problem.is_some() {
            return false;
        }
        self.write(self.active, text);
        self.draft = None;
        true
    }

    fn write(&mut self, place: Place, text: String) {
        let before = self.text_at(place);
        if before == text {
            return;
        }
        self.records[place.row][place.field] = text;
        self.changes.push(Change {
            place,
            text: before,
        });
    }

    fn undo(&mut self) {
        let Some(change) = self.changes.pop() else {
            return;
        };
        self.cancel();
        self.active = change.place;
        self.records[change.place.row][change.place.field] = change.text;
    }

    fn press_while_editing(&mut self, key: &str, is_shift: bool) -> bool {
        match key {
            "Escape" => self.cancel(),
            "Enter" => {
                if self.commit() {
                    self.move_by(1, 0);
                }
            }
            "Tab" => {
                if self.commit() {
                    return self.step(is_shift);
                }
            }
            _ => return false,
        }
        true
    }

    fn press(&mut self, key: &str, is_shift: bool, is_command: bool) -> bool {
        if self.is_editing() {
            return self.press_while_editing(key, is_shift);
        }
        let is_undo = is_command && key == "z";
        if is_undo {
            self.undo();
            return true;
        }
        if is_command {
            return false;
        }
        match key {
            "ArrowUp" => self.move_by(-1, 0),
            "ArrowDown" => self.move_by(1, 0),
            "ArrowLeft" => self.move_by(0, -1),
            "ArrowRight" => self.move_by(0, 1),
            "Home" => self.active.field = 0,
            "End" => self.active.field = LAST_FIELD,
            "Tab" => return self.step(is_shift),
            "Enter" | "F2" => self.edit(),
            "Backspace" | "Delete" => self.edit_with(""),
            _ => return self.press_letter(key),
        }
        true
    }

    fn press_letter(&mut self, key: &str) -> bool {
        let is_letter = key.chars().count() == 1;
        if is_letter {
            self.edit_with(key);
        }
        is_letter
    }

    fn message(&self) -> String {
        if let Some(problem) = self.problem {
            return problem.to_string();
        }
        match self.changes.len() {
            0 => "Every cell as received".to_string(),
            1 => "1 cell changed".to_string(),
            count => format!("{count} cells changed"),
        }
    }
}

fn cell_id_of(base: &str, place: Place) -> String {
    format!("{base}-{}-{}", place.row, place.field)
}

fn active_look_of(is_active: bool) -> Look {
    if is_active {
        return active_look();
    }
    Look::new()
}

fn low_look_of(is_low: bool, field: usize) -> Look {
    let marks_low = is_low && field == 2;
    if marks_low {
        return Look::new()
            .text_color(theme().warning_foreground)
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
}

fn cell_view(place: Place, base: &str, sheet: Signal<Sheet>) -> AnyElement {
    let current = sheet.read();
    let is_active = current.active == place;
    let is_editing = current.is_editing_at(place);
    let is_low = current.is_low(place.row);
    let draft = current.draft.clone().unwrap_or_default();
    let text = shown_text_of(place.field, &current.text_at(place));
    let is_wrong = current.problem.is_some();
    html::table_cell()
        .key(place.field)
        .look(cn([
            cell_look(),
            align_look_of(place.field),
            low_look_of(is_low, place.field),
            active_look_of(is_active),
        ]))
        .id(cell_id_of(base, place))
        .role(Role::GridCell)
        .aria_selected(is_active)
        .on_click({
            let place = place.clone();
            let sheet = sheet.clone();
            move |_| sheet.write().select(place)
        })
        .on_double_click({
            let sheet = sheet.clone();
            move |_| sheet.write().edit()
        })
        .child(text)
        .when(is_editing, |parent| {
            parent.child(
                html::input()
                    .look(cn([editor_look(), align_look_of(place.field)]))
                    .r#type("text")
                    .aria_label(FIELDS[place.field])
                    .aria_invalid(is_wrong)
                    .value(draft)
                    .on_mounted(move |event: FocusHandle| {
                        spawn(async move {
                            control::focus(&event);
                        });
                    })
                    .on_click(move |_: ClickEvent| stop_propagation())
                    .on_input(move |event: FormEvent| sheet.write().type_text(event.value())),
            )
        })
        .into_any_element()
}

pub struct DataGrid04 {
    key: Key,
}

component!(DataGrid04);
ndekoui_gpui::default_new!(DataGrid04);

#[allow(dead_code)]
impl DataGrid04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sheet = use_signal(window, cx, Sheet::new);
        let base = use_id(window, cx);
        let grid = use_signal(window, cx, || None::<FocusHandle>);
        let focus_grid = {
            let grid = grid.clone();
            move || {
                let mounted = grid.peek().clone();
                spawn(async move {
                    if let Some(mounted) = mounted {
                        control::focus(&mounted);
                    }
                });
            }
        };
        let press_key = {
            let sheet = sheet.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let modifiers = event.keystroke.modifiers;
                let is_command = modifiers.control || modifiers.platform;
                let was_editing = sheet.peek().is_editing();
                let is_handled = sheet.write().press(&key, modifiers.shift, is_command);
                if is_handled {
                    prevent_default();
                }
                let has_closed = was_editing && !sheet.peek().is_editing();
                if has_closed {
                    focus_grid();
                }
            }
        };
        let count = sheet.read().records.len();
        let is_wrong = sheet.read().problem.is_some();
        let has_changes = !sheet.read().changes.is_empty();
        div()
            .look(cn([grid_card_look(), Look::new().max_w(rems(48.0))]))
            .role(Role::Region)
            .aria_label("Stock sheet")
            .child(
                div()
                    .look(toolbar_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Stock"),
                    )
                    .child(
                        div()
                            .look(cn([
                                hint_look(),
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .when_data("wrong", |look| {
                                        look.text_color(theme().destructive_ink)
                                    }),
                            ]))
                            .role(Role::Status)
                            .data("wrong", is_wrong)
                            .when(is_wrong, |parent| {
                                parent.child(CircleAlertIcon::new().look(Look::new().size_3p5()))
                            })
                            .child(sheet.read().message()),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(!has_changes)
                            .on_click({
                                let sheet = sheet.clone();
                                move |_| sheet.write().undo()
                            })
                            .child(UndoIcon::new())
                            .child("Undo change"),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .group("grid")
                            .hairline_t()
                            .border_color(theme().border)
                            .overflow_x_scroll(),
                    )
                    .role(Role::Grid)
                    .tabindex(0)
                    .aria_label("Stock, arrow keys move between cells")
                    .on_mounted(move |event: FocusHandle| grid.set(Some(event)))
                    .on_key_down(press_key)
                    .child(
                        html::table()
                            .data("table-fixed", true)
                            .look(Look::new().w_full().min_w(rems(36.0)))
                            .child(html::table_part().child(
                                html::table_row().role(Role::Row).children(
                                    FIELDS.into_iter().enumerate().map(|(field, label)| {
                                        html::table_cell()
                                            .key(label)
                                            .look(cn([
                                                head_look(),
                                                head_width_of(field),
                                                align_look_of(field),
                                            ]))
                                            .role(Role::ColumnHeader)
                                            .child(label)
                                    }),
                                ),
                            ))
                            .child(
                                html::table_part()
                                    .look(Look::new().descendants("tr", |look| {
                                        look.last(|look| {
                                            look.descendants("td", |look| look.border_b_0())
                                        })
                                    }))
                                    .children((0..count).map(|row| {
                                        html::table_row().key(row).role(Role::Row).children(
                                            (0..FIELDS.len()).map(|field| {
                                                cell_view(Place { row, field }, &base, sheet)
                                            }),
                                        )
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        hint_look(),
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_1()
                            .px_3()
                            .py_2(),
                    ]))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(Kbd::new().child("Enter"))
                            .child("edit, then go down"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(Kbd::new().child("Tab"))
                            .child("next cell"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(Kbd::new().child("Esc"))
                            .child("keep the old value"),
                    ),
            )
    }
}
