use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleAlertIcon, UndoIcon};
use ndekoui_dioxus::use_id;

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::kbd::Kbd;

use self::parts::cells::{GRID_CARD, HEAD, HINT, TOOLBAR};
use self::parts::orders::{amount_text, grouped_digits};

const FIELDS: [&str; 5] = ["Item", "Code", "On hand", "Reorder at", "Unit cost"];

const LAST_FIELD: usize = FIELDS.len() - 1;

const CELL: &str = "hairline-b hairline-r border-border relative h-9 cursor-cell truncate px-3 text-[13px] select-none last:border-r-0";

const ACTIVE: &str = "group-focus-within/grid:inset-ring-2 group-focus-within/grid:inset-ring-primary bg-primary/[0.05]";

const EDITOR: &str = "bg-card text-foreground absolute inset-0 z-10 w-full px-3 text-base outline-none inset-ring-2 inset-ring-primary aria-invalid:inset-ring-destructive md:text-[13px]";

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

fn align_class_of(field: usize) -> &'static str {
    if is_number_field(field) {
        return "text-right tabular-nums";
    }
    "text-left"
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

fn active_class_of(is_active: bool) -> &'static str {
    if is_active {
        return ACTIVE;
    }
    ""
}

fn low_class_of(is_low: bool, field: usize) -> &'static str {
    let marks_low = is_low && field == 2;
    if marks_low {
        return "text-warning-foreground font-medium";
    }
    ""
}

fn cell_view(place: Place, base: &str, mut sheet: Signal<Sheet>) -> Element {
    let current = sheet.read();
    let is_active = current.active == place;
    let is_editing = current.is_editing_at(place);
    let is_low = current.is_low(place.row);
    let draft = current.draft.clone().unwrap_or_default();
    let text = shown_text_of(place.field, &current.text_at(place));
    let is_wrong = current.problem.is_some();
    rsx! {
        td {
            key: "{place.field}",
            id: cell_id_of(base, place),
            role: "gridcell",
            aria_selected: "{is_active}",
            class: cn(&[CELL, align_class_of(place.field), low_class_of(is_low, place.field), active_class_of(is_active)]),
            onclick: move |_| sheet.write().select(place),
            ondoubleclick: move |_| sheet.write().edit(),
            "{text}"
            if is_editing {
                input {
                    r#type: "text",
                    aria_label: FIELDS[place.field],
                    aria_invalid: "{is_wrong}",
                    value: draft,
                    class: cn(&[EDITOR, align_class_of(place.field)]),
                    onmounted: move |event: MountedEvent| async move {
                        let _ = event.set_focus(true).await;
                    },
                    onclick: move |event: MouseEvent| event.stop_propagation(),
                    ondoubleclick: move |event: MouseEvent| event.stop_propagation(),
                    oninput: move |event: FormEvent| sheet.write().type_text(event.value()),
                }
            }
        }
    }
}

#[component]
pub fn DataGrid04() -> Element {
    let mut sheet = use_signal(Sheet::new);
    let base = use_id();
    let mut grid = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let focus_grid = move || {
        let mounted = grid.peek().clone();
        spawn(async move {
            if let Some(mounted) = mounted {
                let _ = mounted.set_focus(true).await;
            }
        });
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let modifiers = event.modifiers();
        let is_command = modifiers.ctrl() || modifiers.meta();
        let was_editing = sheet.peek().is_editing();
        let is_handled = sheet.write().press(&key, modifiers.shift(), is_command);
        if is_handled {
            event.prevent_default();
        }
        let has_closed = was_editing && !sheet.peek().is_editing();
        if has_closed {
            focus_grid();
        }
    };
    let count = sheet.read().records.len();
    let is_wrong = sheet.read().problem.is_some();
    let has_changes = !sheet.read().changes.is_empty();
    let active_id = cell_id_of(&base, sheet.read().active);
    rsx! {
        section { aria_label: "Stock sheet", class: cn(&[GRID_CARD, "max-w-3xl"]),
            div { class: TOOLBAR,
                h3 { class: "text-sm font-medium", "Stock" }
                p {
                    role: "status",
                    "data-wrong": is_wrong.then_some(""),
                    class: cn(&[HINT, "data-wrong:text-destructive-ink flex items-center gap-1.5"]),
                    if is_wrong {
                        CircleAlertIcon { class: "size-3.5" }
                    }
                    {sheet.read().message()}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "ml-auto",
                    disabled: !has_changes,
                    onclick: move |_| sheet.write().undo(),
                    UndoIcon {}
                    "Undo change"
                }
            }
            div {
                role: "grid",
                tabindex: "0",
                aria_label: "Stock, arrow keys move between cells",
                aria_activedescendant: active_id,
                class: "group/grid hairline-t border-border overflow-x-auto outline-none",
                onmounted: move |event: MountedEvent| grid.set(Some(event.data())),
                onkeydown: press_key,
                table { role: "presentation", class: "w-full min-w-xl table-fixed border-separate border-spacing-0",
                    thead {
                        tr { role: "row",
                            for (field, label) in FIELDS.into_iter().enumerate() {
                                th { key: "{label}", role: "columnheader", class: cn(&[HEAD, "first:w-44", align_class_of(field)]), "{label}" }
                            }
                        }
                    }
                    tbody { class: "[&>tr:last-child>td]:border-b-0",
                        for row in 0..count {
                            tr { key: "{row}", role: "row",
                                {(0..FIELDS.len()).map(|field| cell_view(Place { row, field }, &base, sheet))}
                            }
                        }
                    }
                }
            }
            p { class: cn(&[HINT, "hairline-t border-border flex flex-wrap items-center gap-x-3 gap-y-1 px-3 py-2"]),
                span { class: "flex items-center gap-1.5",
                    Kbd { "Enter" }
                    "edit, then go down"
                }
                span { class: "flex items-center gap-1.5",
                    Kbd { "Tab" }
                    "next cell"
                }
                span { class: "flex items-center gap-1.5",
                    Kbd { "Esc" }
                    "keep the old value"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
