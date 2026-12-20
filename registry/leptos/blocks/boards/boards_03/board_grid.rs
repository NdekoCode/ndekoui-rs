use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::dnd::use_droppable;
use ndekoui_leptos::icons::{PlusIcon, TriangleAlertIcon};
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMotion, PresenceRow, SpringOptions, Target, Transition, use_presence,
    use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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
fn tally_of(column: &'static Column, count: Signal<usize>) -> AnyView {
    let value = Signal::derive(move || count.get() as f64);
    let has_limit = column.limit.is_some();
    if !has_limit {
        return view! {
            <span>
                <MotionNumber value=value />
                <span class="sr-only">" cards"</span>
            </span>
        }
        .into_any();
    }
    let text = Signal::derive(move || phrase_of(column, count.get()));
    let spoken = Signal::derive(move || spoken_count_of(column, count.get()));
    view! { <WordRoll text=text value=value accessible_text=spoken /> }.into_any()
}

/// The signature of the board: past its limit, the header tints and its
/// count rolls to Over by.
#[component]
fn ColumnHeader(
    column: &'static Column,
    #[prop(into)] count: Signal<usize>,
    #[prop(into)] view: Signal<View>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let alert_motion = Signal::derive(move || alert_motion_of(should_reduce_motion.get()));
    let is_over = Signal::derive(move || is_over_of(column, count.get()));
    let alert = use_presence(is_over, alert_motion);
    let header_class = move || {
        let shape = header_shape_of(view.get());
        let tone = header_tone_of(is_over.get());
        cn(&[HEADER, shape, tone])
    };
    let count_class = move || {
        let tone = count_tone_of(is_over.get());
        cn(&[COUNT, tone])
    };
    let dot_class = cn(&["size-2 shrink-0 rounded-full", column.dot]);
    let tally = tally_of(column, count);
    view! {
        <div class=header_class>
            <span aria-hidden="true" class=dot_class></span>
            <h2 class="min-w-0 truncate text-[13px] font-medium">{column.name}</h2>
            <span class=count_class>
                <Show when=move || alert.is_mounted()>
                    <span class="flex" style=move || alert.style() node_ref=alert.node()>
                        <TriangleAlertIcon class="size-3.5" />
                    </span>
                </Show>
                {tally}
            </span>
        </div>
    }
}

#[component]
pub fn ColumnHeaders(
    #[prop(into)] cards: Signal<Vec<Card>>,
    #[prop(into)] view: Signal<View>,
) -> impl IntoView {
    let headers = COLUMNS.iter().map(move |column| {
        let count = Memo::new(move |_| cards.with(|all| count_in(all, column.id)));
        view! { <ColumnHeader column=column count=count view=view /> }
    });
    view! { <div class="grid grid-cols-4 gap-3">{headers.collect_view()}</div> }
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
    #[prop(into)] label: String,
    class: &'static str,
    children: Children,
) -> impl IntoView {
    let droppable = use_droppable(id);
    let classes = move || {
        let tone = target_tone_of(droppable.is_over());
        cn(&[DROP_AREA, class, tone])
    };
    view! {
        <div data-ndekoui-dnd=move || droppable.mark() role="group" aria-label=label class=classes>
            {children()}
        </div>
    }
}

/// Whether `card` is the card just added, read once as the card mounts.
fn is_fresh_of(fresh_id: Signal<Option<String>>, card: &Card) -> bool {
    let is_fresh = |fresh: &Option<String>| fresh.as_ref() == Some(&card.id);
    fresh_id.with_untracked(is_fresh)
}

#[component]
fn CardList(
    #[prop(into)] cards: Signal<Vec<Card>>,
    fresh_id: Signal<Option<String>>,
    motion: CardMotion,
) -> impl IntoView {
    let row = move |card: Card| {
        let is_fresh = is_fresh_of(fresh_id, &card);
        view! {
            <li>
                <TaskCard card=card is_fresh=is_fresh motion=motion />
            </li>
        }
    };
    view! {
        <ul class="flex flex-col gap-2">
            <For each=move || cards.get() key=|card| card.id.clone() children=row />
        </ul>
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
    fade: Signal<PresenceMotion>,
    column: &'static Column,
    hint_id: String,
    text: Signal<String>,
    on_open: Callback<ColumnId>,
    on_close: Callback<()>,
    on_type: Callback<String>,
    on_add: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade);
    let style = move || presence.style();
    if !is_open {
        let open = move |_| on_open.run(column.id);
        return view! {
            <div style=style node_ref=presence.node()>
                <button
                    type="button"
                    data-add=column.id.value()
                    on:click=open
                    class=ADD_BUTTON
                >
                    <PlusIcon class="size-4" />
                    "Add card"
                </button>
            </div>
        }
        .into_any();
    }
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_add.run(());
    };
    let leave_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.run(());
    };
    let label = format!("New card in {}", column.name);
    let max_length = TITLE_MAX_LENGTH.to_string();
    let described_by = hint_id.clone();
    view! {
        <form
            novalidate=true
            on:submit=submit
            class="flex flex-col gap-1.5"
            style=style
            node_ref=presence.node()
        >
            <Input
                size=ControlSize::Sm
                attr:data-composer=column.id.value()
                value=text
                attr:maxlength=max_length
                attr:autocomplete="off"
                attr:placeholder="Card title"
                attr:aria-label=label
                aria_describedby=described_by
                on:keydown=leave_on_escape
                on_value_change=on_type
            />
            <p id=hint_id class=HINT>
                <Kbd>"Enter"</Kbd>
                " adds "
                <Kbd>"Esc"</Kbd>
                " leaves"
            </p>
        </form>
    }
    .into_any()
}

/// Enter adds the card and keeps the field for the next one; Escape
/// leaves.
#[component]
fn QuickAdd(
    column: &'static Column,
    #[prop(into)] is_open: Signal<bool>,
    text: Signal<String>,
    on_open: Callback<ColumnId>,
    on_close: Callback<()>,
    on_type: Callback<String>,
    on_add: Callback<()>,
) -> impl IntoView {
    let hint_id = use_id();
    let fade = Signal::stored(fade_presence());
    let slots = use_swap(is_open, is_open_of);
    let slot = move |row: PresenceItem<bool, bool>| {
        view! {
            <QuickAddSlot
                is_open=row.item
                presence=row.presence
                fade=fade
                column=column
                hint_id=hint_id.clone()
                text=text
                on_open=on_open
                on_close=on_close
                on_type=on_type
                on_add=on_add
            />
        }
    };
    view! { <For each=move || slots.rows() key=|row| row.key children=slot /> }
}

#[component]
pub fn BoardColumns(
    #[prop(into)] cards: Signal<Vec<Card>>,
    #[prop(into)] composer_column: Signal<Option<ColumnId>>,
    #[prop(into)] composer_text: Signal<String>,
    #[prop(into)] fresh_id: Signal<Option<String>>,
    motion: CardMotion,
    on_open_composer: Callback<ColumnId>,
    on_close_composer: Callback<()>,
    on_type_composer: Callback<String>,
    on_add_card: Callback<()>,
) -> impl IntoView {
    let columns = COLUMNS.iter().map(move |column| {
        let column_cards = Memo::new(move |_| cards.with(|all| cards_in(all, column.id)));
        let is_empty = move || column_cards.with(Vec::is_empty);
        let is_open = Memo::new(move |_| composer_column.get() == Some(column.id));
        view! {
            <DropArea id=drop_id_of(column.id, None) label=column.name class=COLUMN_AREA>
                <CardList cards=column_cards fresh_id=fresh_id motion=motion />
                <Show when=is_empty>
                    <p class=EMPTY_COLUMN>"Drop a card here"</p>
                </Show>
                <QuickAdd
                    column=column
                    is_open=is_open
                    text=composer_text
                    on_open=on_open_composer
                    on_close=on_close_composer
                    on_type=on_type_composer
                    on_add=on_add_card
                />
            </DropArea>
        }
    });
    view! { <div class="grid grid-cols-4 gap-3">{columns.collect_view()}</div> }
}

fn lane_count_of(cards: &[Card], lane: LaneId) -> usize {
    let in_lane = cards.iter().filter(|card| card.assignee == lane);
    in_lane.count()
}

#[component]
fn Lane(
    lane: LaneId,
    cards: Signal<Vec<Card>>,
    fresh_id: Signal<Option<String>>,
    motion: CardMotion,
) -> impl IntoView {
    let lane_name = lane_name_of(lane);
    let cards_word = move || {
        let count = cards.with(|all| lane_count_of(all, lane));
        cards_word_of(count)
    };
    let cells = COLUMNS.iter().map(move |column| {
        let cell_cards = Memo::new(move |_| cards.with(|all| cards_in_cell(all, column.id, lane)));
        let label = format!("{}, {lane_name}", column.name);
        view! {
            <DropArea id=drop_id_of(column.id, Some(lane)) label=label class=CELL_AREA>
                <CardList cards=cell_cards fresh_id=fresh_id motion=motion />
            </DropArea>
        }
    });
    view! {
        <section aria-label=lane_name class="flex flex-col gap-2">
            <h3 class="flex items-center gap-2 px-1 text-[13px] font-medium">
                <LaneMark lane=lane />
                {lane_name}
                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                    {cards_word}
                </span>
            </h3>
            <div class="grid grid-cols-4 gap-3">{cells.collect_view()}</div>
        </section>
    }
}

/// One lane per person: a card dropped in another lane changes hands.
#[component]
pub fn Swimlanes(
    #[prop(into)] cards: Signal<Vec<Card>>,
    #[prop(into)] fresh_id: Signal<Option<String>>,
    motion: CardMotion,
) -> impl IntoView {
    let lanes = Memo::new(move |_| cards.with(|all| lanes_of(all)));
    let lane_of = move |lane: LaneId| {
        view! { <Lane lane=lane cards=cards fresh_id=fresh_id motion=motion /> }
    };
    view! {
        <div class="flex flex-col gap-4">
            <For each=move || lanes.get() key=|lane| *lane children=lane_of />
        </div>
    }
}
