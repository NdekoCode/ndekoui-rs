use dioxus::prelude::*;
use ndekoui_dioxus::dnd::use_droppable;
use ndekoui_dioxus::icons::{PlusIcon, TriangleAlertIcon};
use ndekoui_dioxus::motion::{
    PresenceMotion, PresenceRow, SpringOptions, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::board_dnd::drop_id_of;
use super::data::{COLUMNS, Card, Column, ColumnId, LaneId, TITLE_MAX_LENGTH};
use super::session::{View, cards_in, cards_in_cell, count_in, lane_name_of, lanes_of, over_by_of};
use super::task_card::{CardMotion, LaneMark, OPACITY_DEFAULT, TaskCard};

const HEADER: &str = "flex h-10 min-w-0 items-center gap-2 px-3 transition-colors duration-300 ease-(--ease-out-strong)";

const COUNT: &str =
    "ms-auto flex shrink-0 items-center gap-1 text-xs tabular-nums transition-colors duration-300";

const DROP_AREA: &str = "transition-[background-color,box-shadow] duration-150";

const COLUMN_AREA: &str =
    "bg-foreground/[0.03] relative flex min-h-48 flex-col gap-2 rounded-b-xl p-2";

const CELL_AREA: &str = "bg-foreground/[0.03] flex min-h-16 flex-col rounded-xl p-2";

const EMPTY_COLUMN: &str = "hairline-border border-foreground/20 text-muted-foreground flex h-16 items-center justify-center rounded-lg border-dashed px-3 text-center text-xs";

const ADD_BUTTON: &str = "text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full shrink-0 cursor-pointer items-center gap-2 rounded-md px-2 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const HINT: &str = "text-muted-foreground flex flex-wrap items-center gap-1 px-0.5 text-[11px]";

/// motion's own spring for a scale that names no transition.
const SCALE_DEFAULT: Transition = Transition::Spring(SpringOptions::physical(550.0, 30.0, 1.0));

const ALERT_IN: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        opacity_transition: Some(OPACITY_DEFAULT),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        opacity_transition: Some(OPACITY_DEFAULT),
        ..Target::NONE
    },
    transition: SCALE_DEFAULT,
    delay: 0.0,
    exit_transition: SCALE_DEFAULT,
    exit_delay: 0.0,
};

const ALERT_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: OPACITY_DEFAULT,
    exit_delay: 0.0,
};

fn alert_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ALERT_FADE;
    }
    ALERT_IN
}

pub fn cards_word_of(count: usize) -> String {
    if count == 1 {
        return "1 card".to_string();
    }
    format!("{count} cards")
}

fn phrase_of(column: &Column, count: usize) -> String {
    let over = over_by_of(column, count);
    if over > 0 {
        return format!("Over by {over}");
    }
    let limit = column.limit.unwrap_or_default();
    format!("{count} of {limit}")
}

fn spoken_count_of(column: &Column, count: usize) -> String {
    let cards = cards_word_of(count);
    let over = over_by_of(column, count);
    let limit = column.limit.unwrap_or_default();
    if over > 0 {
        return format!("{cards}, over its limit of {limit} by {over}");
    }
    format!("{cards}, limit {limit}")
}

fn is_over_of(column: &Column, count: usize) -> bool {
    let over = over_by_of(column, count);
    over > 0
}

/// On the board the header caps its column; above the lanes it stands
/// alone.
fn header_shape_of(view: View) -> &'static str {
    if view == View::Board {
        return "rounded-t-xl";
    }
    "rounded-xl"
}

fn header_tone_of(is_over: bool) -> &'static str {
    if is_over {
        return "bg-warning/15";
    }
    "bg-foreground/[0.03]"
}

fn count_tone_of(is_over: bool) -> &'static str {
    if is_over {
        return "text-warning-foreground font-medium";
    }
    "text-muted-foreground"
}

/// The count of a column: a phrase that rolls to Over by when the column
/// has a limit, a rolling number when it has none.
fn tally_of(column: &'static Column, count: usize) -> Element {
    let value = count as f64;
    let has_limit = column.limit.is_some();
    if !has_limit {
        return rsx! {
            span {
                MotionNumber { value }
                span { class: "sr-only", " cards" }
            }
        };
    }
    let text = phrase_of(column, count);
    let spoken = spoken_count_of(column, count);
    rsx! {
        WordRoll { text, value, accessible_text: spoken }
    }
}

/// The signature of the board: past its limit, the header tints and its
/// count rolls to Over by.
#[component]
fn ColumnHeader(column: &'static Column, count: usize, view: View) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let alert_motion = alert_motion_of(should_reduce_motion());
    let is_over = is_over_of(column, count);
    let alert = use_presence(is_over, alert_motion);
    let shape = header_shape_of(view);
    let tone = header_tone_of(is_over);
    let header_class = cn(&[HEADER, shape, tone]);
    let count_tone = count_tone_of(is_over);
    let count_class = cn(&[COUNT, count_tone]);
    let dot_class = cn(&["size-2 shrink-0 rounded-full", column.dot]);
    let tally = tally_of(column, count);
    rsx! {
        div { class: header_class,
            span { "aria-hidden": "true", class: dot_class }
            h2 { class: "min-w-0 truncate text-[13px] font-medium", {column.name} }
            span { class: count_class,
                if alert.is_mounted() {
                    span {
                        class: "flex",
                        style: alert.style(),
                        "data-ndekoui-presence": alert.mark(),
                        onmounted: move |event| alert.on_mounted(event),
                        TriangleAlertIcon { class: "size-3.5" }
                    }
                }
                {tally}
            }
        }
    }
}

#[component]
pub fn ColumnHeaders(cards: Vec<Card>, view: View) -> Element {
    rsx! {
        div { class: "grid grid-cols-4 gap-3",
            for column in COLUMNS.iter() {
                ColumnHeader {
                    key: "{column.name}",
                    column,
                    count: count_in(&cards, column.id),
                    view,
                }
            }
        }
    }
}

fn target_tone_of(is_over: bool) -> &'static str {
    if is_over {
        return "bg-primary/[0.06] ring-2 ring-primary/25";
    }
    ""
}

/// A column or a cell takes a drop anywhere, even when it is empty.
#[component]
fn DropArea(
    id: String,
    #[props(into)] label: String,
    class: &'static str,
    children: Element,
) -> Element {
    let droppable = use_droppable(id);
    let is_over = droppable.is_over();
    let tone = target_tone_of(is_over);
    let classes = cn(&[DROP_AREA, class, tone]);
    rsx! {
        div {
            "data-ndekoui-dnd": droppable.mark(),
            role: "group",
            aria_label: label,
            class: classes,
            {children}
        }
    }
}

/// Whether `card` is the card just added, read once as the card mounts.
fn is_fresh_of(fresh_id: &Option<String>, card: &Card) -> bool {
    fresh_id.as_ref() == Some(&card.id)
}

#[component]
fn CardList(cards: Vec<Card>, fresh_id: Option<String>, motion: CardMotion) -> Element {
    rsx! {
        ul { class: "flex flex-col gap-2",
            for card in cards {
                li { key: "{card.id}",
                    TaskCard {
                        is_fresh: is_fresh_of(&fresh_id, &card),
                        card: card.clone(),
                        motion,
                    }
                }
            }
        }
    }
}

fn is_open_of(is_open: &bool) -> bool {
    *is_open
}

/// The add button, or the field that adds cards: they swap in place.
#[component]
fn QuickAddSlot(
    is_open: bool,
    presence: PresenceRow,
    column: &'static Column,
    hint_id: String,
    text: String,
    on_open: EventHandler<ColumnId>,
    on_close: EventHandler<()>,
    on_type: EventHandler<String>,
    on_add: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    if !is_open {
        return rsx! {
            div {
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                button {
                    r#type: "button",
                    "data-add": column.id.value(),
                    onclick: move |_| on_open.call(column.id),
                    class: ADD_BUTTON,
                    PlusIcon { class: "size-4" }
                    "Add card"
                }
            }
        };
    }
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_add.call(());
    };
    let leave_on_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        on_close.call(());
    };
    let label = format!("New card in {}", column.name);
    let max_length = TITLE_MAX_LENGTH.to_string();
    let described_by = hint_id.clone();
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            class: "flex flex-col gap-1.5",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Input {
                size: ControlSize::Sm,
                "data-composer": column.id.value(),
                value: text,
                maxlength: max_length,
                autocomplete: "off",
                placeholder: "Card title",
                aria_label: label,
                aria_describedby: described_by,
                onkeydown: leave_on_escape,
                on_value_change: move |value: String| on_type.call(value),
            }
            p { id: hint_id, class: HINT,
                Kbd { "Enter" }
                " adds "
                Kbd { "Esc" }
                " leaves"
            }
        }
    }
}

/// Enter adds the card and keeps the field for the next one; Escape
/// leaves.
#[component]
fn QuickAdd(
    column: &'static Column,
    is_open: bool,
    text: String,
    on_open: EventHandler<ColumnId>,
    on_close: EventHandler<()>,
    on_type: EventHandler<String>,
    on_add: EventHandler<()>,
) -> Element {
    let hint_id = use_id();
    let slots = use_swap(&is_open, is_open_of);
    let rows = slots.rows();
    rsx! {
        for row in rows {
            QuickAddSlot {
                key: "{row.key}",
                is_open: row.item,
                presence: row.presence,
                column,
                hint_id: hint_id.clone(),
                text: text.clone(),
                on_open,
                on_close,
                on_type,
                on_add,
            }
        }
    }
}

#[component]
pub fn BoardColumns(
    cards: Vec<Card>,
    composer_column: Option<ColumnId>,
    composer_text: String,
    fresh_id: Option<String>,
    motion: CardMotion,
    on_open_composer: EventHandler<ColumnId>,
    on_close_composer: EventHandler<()>,
    on_type_composer: EventHandler<String>,
    on_add_card: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "grid grid-cols-4 gap-3",
            for column in COLUMNS.iter() {
                BoardColumn {
                    key: "{column.name}",
                    column,
                    cards: cards_in(&cards, column.id),
                    is_open: composer_column == Some(column.id),
                    composer_text: composer_text.clone(),
                    fresh_id: fresh_id.clone(),
                    motion,
                    on_open_composer,
                    on_close_composer,
                    on_type_composer,
                    on_add_card,
                }
            }
        }
    }
}

#[component]
fn BoardColumn(
    column: &'static Column,
    cards: Vec<Card>,
    is_open: bool,
    composer_text: String,
    fresh_id: Option<String>,
    motion: CardMotion,
    on_open_composer: EventHandler<ColumnId>,
    on_close_composer: EventHandler<()>,
    on_type_composer: EventHandler<String>,
    on_add_card: EventHandler<()>,
) -> Element {
    let is_empty = cards.is_empty();
    rsx! {
        DropArea {
            id: drop_id_of(column.id, None),
            label: column.name,
            class: COLUMN_AREA,
            CardList { cards, fresh_id, motion }
            if is_empty {
                p { class: EMPTY_COLUMN, "Drop a card here" }
            }
            QuickAdd {
                column,
                is_open,
                text: composer_text,
                on_open: on_open_composer,
                on_close: on_close_composer,
                on_type: on_type_composer,
                on_add: on_add_card,
            }
        }
    }
}

fn lane_count_of(cards: &[Card], lane: LaneId) -> usize {
    let in_lane = cards.iter().filter(|card| card.assignee == lane);
    in_lane.count()
}

#[component]
fn Lane(lane: LaneId, cards: Vec<Card>, fresh_id: Option<String>, motion: CardMotion) -> Element {
    let lane_name = lane_name_of(lane);
    let lane_count = lane_count_of(&cards, lane);
    let cards_word = cards_word_of(lane_count);
    rsx! {
        section { aria_label: lane_name, class: "flex flex-col gap-2",
            h3 { class: "flex items-center gap-2 px-1 text-[13px] font-medium",
                LaneMark { lane }
                {lane_name}
                span { class: "text-muted-foreground text-xs font-normal tabular-nums",
                    "{cards_word}"
                }
            }
            div { class: "grid grid-cols-4 gap-3",
                for column in COLUMNS.iter() {
                    DropArea {
                        key: "{column.name}",
                        id: drop_id_of(column.id, Some(lane)),
                        label: format!("{}, {lane_name}", column.name),
                        class: CELL_AREA,
                        CardList {
                            cards: cards_in_cell(&cards, column.id, lane),
                            fresh_id: fresh_id.clone(),
                            motion,
                        }
                    }
                }
            }
        }
    }
}

/// One lane per person: a card dropped in another lane changes hands.
#[component]
pub fn Swimlanes(cards: Vec<Card>, fresh_id: Option<String>, motion: CardMotion) -> Element {
    let lanes = lanes_of(&cards);
    rsx! {
        div { class: "flex flex-col gap-4",
            for lane in lanes {
                Lane {
                    key: "{lane:?}",
                    lane,
                    cards: cards.clone(),
                    fresh_id: fresh_id.clone(),
                    motion,
                }
            }
        }
    }
}
