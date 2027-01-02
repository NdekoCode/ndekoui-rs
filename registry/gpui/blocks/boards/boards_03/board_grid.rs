use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::dnd::use_droppable;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PlusIcon, TriangleAlertIcon};
use ndekoui_gpui::motion::{
    PresenceMotion, PresenceRow, SpringOptions, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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

fn header_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .min_w_0()
        .items_center()
        .gap_2()
        .px_3()
        .transition(Moves::COLORS, 300, Curve::OutStrong)
}

fn count_look() -> Look {
    Look::new()
        .ml_auto()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn drop_area_look() -> Look {
    Look::new().transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
}

fn column_area_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .flex()
        .min_h_48()
        .flex_col()
        .gap_2()
        .rounded_b(theme().radius_xl)
        .p_2()
}

fn cell_area_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_h_16()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_2()
}

fn empty_column_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .flex()
        .h_16()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .border_dashed()
        .px_3()
        .text_center()
        .text_xs()
        .line_height(rems(1.0))
}

fn add_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.05))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .px_0p5()
        .text_size(px(11.0))
}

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

fn header_shape_of(view: View) -> Look {
    if view == View::Board {
        return Look::new().rounded_t(theme().radius_xl);
    }
    Look::new().rounded(theme().radius_xl)
}

fn header_tone_of(is_over: bool) -> Look {
    if is_over {
        return Look::new().bg(theme().warning.opacity(0.15));
    }
    Look::new().bg(theme().foreground.opacity(0.03))
}

fn count_tone_of(is_over: bool) -> Look {
    if is_over {
        return Look::new()
            .text_color(theme().warning_foreground)
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn tally_of(column: &'static Column, count: usize) -> AnyElement {
    let value = count as f64;
    let has_limit = column.limit.is_some();
    if !has_limit {
        return div()
            .child(MotionNumber::new().value(value))
            .child(div().look(Look::new().sr_only()).child(" cards"))
            .into_any_element();
    }
    let text = phrase_of(column, count);
    let spoken = spoken_count_of(column, count);
    WordRoll::new()
        .text(text)
        .value(value)
        .accessible_text(spoken)
        .into_any_element()
}

struct ColumnHeader {
    key: Key,
    column: &'static Column,
    count: usize,
    view: View,
}

component!(ColumnHeader);

impl ColumnHeader {
    #[track_caller]
    pub fn new(column: &'static Column, view: View) -> Self {
        Self {
            key: Key::here(),
            column,
            count: 0,
            view,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for ColumnHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            column,
            count,
            view,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let alert_motion = alert_motion_of(should_reduce_motion());
        let is_over = is_over_of(column, count);
        let alert = use_presence(window, cx, is_over, alert_motion);
        let shape = header_shape_of(view);
        let tone = header_tone_of(is_over);
        let own_header_look = cn([header_look(), shape, tone]);
        let count_tone = count_tone_of(is_over);
        let own_count_look = cn([count_look(), count_tone]);
        let dot_look = cn([
            Look::new().size_2().flex_shrink_0().rounded_full(),
            (column.dot)(),
        ]);
        let tally = tally_of(column, count);
        div()
            .look(own_header_look)
            .child(div().look(dot_look).data("aria-hidden", true))
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(column.name),
            )
            .child(
                div()
                    .look(own_count_look)
                    .when(alert.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex(), alert.look()]))
                                .child(TriangleAlertIcon::new().look(Look::new().size_3p5()))
                                .carried(alert),
                        )
                    })
                    .child(tally),
            )
    }
}

pub struct ColumnHeaders {
    key: Key,
    cards: Vec<Card>,
    view: View,
}

component!(ColumnHeaders);

#[allow(dead_code)]
impl ColumnHeaders {
    #[track_caller]
    pub fn new(cards: Vec<Card>, view: View) -> Self {
        Self {
            key: Key::here(),
            cards,
            view,
        }
    }
}

impl RenderOnce for ColumnHeaders {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { cards, view, .. } = self;

        div()
            .look(Look::new().grid().grid_cols(4).gap_3())
            .children(COLUMNS.iter().map(|column| {
                ColumnHeader::new(column, view)
                    .key(column.name)
                    .count(count_in(&cards, column.id))
            }))
    }
}

fn target_tone_of(is_over: bool) -> Look {
    if is_over {
        return Look::new()
            .bg(theme().primary.opacity(0.06))
            .ring(px(2.0), theme().primary.opacity(0.25));
    }
    Look::new()
}

struct DropArea {
    key: Key,
    id: String,
    label: String,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DropArea);

impl DropArea {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            label: String::new(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for DropArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DropArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            look,
            children,
            ..
        } = self;

        let droppable = use_droppable(window, cx, id);
        let is_over = droppable.is_over();
        let tone = target_tone_of(is_over);
        let looks = cn([drop_area_look(), look, tone]);
        div()
            .look(looks)
            .role(Role::Group)
            .aria_label(label)
            .children(children)
            .child(droppable.probe())
    }
}

fn is_fresh_of(fresh_id: &Option<String>, card: &Card) -> bool {
    fresh_id.as_ref() == Some(&card.id)
}

struct CardList {
    key: Key,
    cards: Vec<Card>,
    fresh_id: Option<String>,
    motion: CardMotion,
}

component!(CardList);

impl CardList {
    #[track_caller]
    pub fn new(cards: Vec<Card>, motion: CardMotion) -> Self {
        Self {
            key: Key::here(),
            cards,
            fresh_id: None,
            motion,
        }
    }

    pub fn fresh_id(mut self, fresh_id: impl Into<String>) -> Self {
        self.fresh_id = Some(fresh_id.into());
        self
    }
}

impl RenderOnce for CardList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cards,
            fresh_id,
            motion,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::List)
            .children(cards.into_iter().map(|card| {
                div().id(card.id.clone()).child(
                    TaskCard::new(card.clone(), motion).is_fresh(is_fresh_of(&fresh_id, &card)),
                )
            }))
    }
}

fn is_open_of(is_open: &bool) -> bool {
    *is_open
}

#[allow(dead_code)]
struct QuickAddSlot {
    key: Key,
    is_open: bool,
    presence: PresenceRow,
    column: &'static Column,
    hint_id: String,
    text: String,
    on_open: EventHandler<ColumnId>,
    on_close: EventHandler<()>,
    on_type: EventHandler<String>,
    on_add: EventHandler<()>,
}

component!(QuickAddSlot);

#[allow(dead_code)]
impl QuickAddSlot {
    #[track_caller]
    pub fn new(presence: PresenceRow, column: &'static Column) -> Self {
        Self {
            key: Key::here(),
            is_open: false,
            presence,
            column,
            hint_id: String::new(),
            text: String::new(),
            on_open: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
            on_type: Callback::new(|_| {}),
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn hint_id(mut self, hint_id: impl Into<String>) -> Self {
        self.hint_id = hint_id.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(ColumnId) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(()) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderOnce for QuickAddSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_open,
            presence,
            column,
            text,
            on_open,
            on_close,
            on_type,
            on_add,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        if !is_open {
            return div()
                .look(presence.look())
                .child(
                    html::button()
                        .look(add_button_look())
                        .data(format!("add={}", column.id.value()), true)
                        .on_click(move |_| on_open.call(column.id))
                        .child(PlusIcon::new().look(Look::new().size_4()))
                        .child("Add card"),
                )
                .carried(presence)
                .into_any_element();
        }
        let submit = move |_: FormEvent| {
            prevent_default();
            on_add.call(());
        };
        let leave_on_escape = move |event: KeyDownEvent| {
            if html::key_of(&event) != WebKey::Escape {
                return;
            }
            prevent_default();
            on_close.call(());
        };
        let label = format!("New card in {}", column.name);
        let max_length = TITLE_MAX_LENGTH.to_string();
        control::form(
            submit,
            div()
                .look(cn([
                    Look::new().flex().flex_col().gap_1p5(),
                    presence.look(),
                ]))
                .child(
                    Input::new()
                        .size(ControlSize::Sm)
                        .data(format!("composer={}", column.id.value()), true)
                        .value(text)
                        .maxlength(max_length)
                        .placeholder("Card title")
                        .aria_label(label)
                        .on_key_down(leave_on_escape)
                        .on_value_change(move |value: String| on_type.call(value)),
                )
                .child(
                    div()
                        .look(hint_look())
                        .child(Kbd::new().child("Enter"))
                        .child(" adds ")
                        .child(Kbd::new().child("Esc"))
                        .child(" leaves"),
                )
                .carried(presence),
        )
        .into_any_element()
    }
}

struct QuickAdd {
    key: Key,
    column: &'static Column,
    is_open: bool,
    text: String,
    on_open: EventHandler<ColumnId>,
    on_close: EventHandler<()>,
    on_type: EventHandler<String>,
    on_add: EventHandler<()>,
}

roots!(QuickAdd);

impl QuickAdd {
    #[track_caller]
    pub fn new(column: &'static Column) -> Self {
        Self {
            key: Key::here(),
            column,
            is_open: false,
            text: String::new(),
            on_open: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
            on_type: Callback::new(|_| {}),
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(ColumnId) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(()) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderRoots for QuickAdd {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            column,
            is_open,
            text,
            on_open,
            on_close,
            on_type,
            on_add,
            ..
        } = self;

        let hint_id = use_id(window, cx);
        let slots = use_swap(window, cx, &is_open, is_open_of);
        let rows = slots.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            QuickAddSlot::new(row.presence, column)
                .key(row.key.to_string())
                .is_open(row.item)
                .hint_id(hint_id.clone())
                .text(text.clone())
                .on_open({
                    let on_open = on_open.clone();
                    move |event| on_open.call(event)
                })
                .on_close({
                    let on_close = on_close.clone();
                    move |event| on_close.call(event)
                })
                .on_type({
                    let on_type = on_type.clone();
                    move |event| on_type.call(event)
                })
                .on_add({
                    let on_add = on_add.clone();
                    move |event| on_add.call(event)
                })
        }))
    }
}

pub struct BoardColumns {
    key: Key,
    cards: Vec<Card>,
    composer_column: Option<ColumnId>,
    composer_text: String,
    fresh_id: Option<String>,
    motion: CardMotion,
    on_open_composer: EventHandler<ColumnId>,
    on_close_composer: EventHandler<()>,
    on_type_composer: EventHandler<String>,
    on_add_card: EventHandler<()>,
}

component!(BoardColumns);

#[allow(dead_code)]
impl BoardColumns {
    #[track_caller]
    pub fn new(cards: Vec<Card>, motion: CardMotion) -> Self {
        Self {
            key: Key::here(),
            cards,
            composer_column: None,
            composer_text: String::new(),
            fresh_id: None,
            motion,
            on_open_composer: Callback::new(|_| {}),
            on_close_composer: Callback::new(|_| {}),
            on_type_composer: Callback::new(|_| {}),
            on_add_card: Callback::new(|_| {}),
        }
    }

    pub fn composer_column(mut self, composer_column: ColumnId) -> Self {
        self.composer_column = Some(composer_column);
        self
    }

    pub fn composer_text(mut self, composer_text: impl Into<String>) -> Self {
        self.composer_text = composer_text.into();
        self
    }

    pub fn fresh_id(mut self, fresh_id: impl Into<String>) -> Self {
        self.fresh_id = Some(fresh_id.into());
        self
    }

    pub fn on_open_composer(mut self, on_open_composer: impl Fn(ColumnId) + 'static) -> Self {
        self.on_open_composer = Callback::new(on_open_composer);
        self
    }

    pub fn on_close_composer(mut self, on_close_composer: impl Fn(()) + 'static) -> Self {
        self.on_close_composer = Callback::new(on_close_composer);
        self
    }

    pub fn on_type_composer(mut self, on_type_composer: impl Fn(String) + 'static) -> Self {
        self.on_type_composer = Callback::new(on_type_composer);
        self
    }

    pub fn on_add_card(mut self, on_add_card: impl Fn(()) + 'static) -> Self {
        self.on_add_card = Callback::new(on_add_card);
        self
    }
}

impl RenderOnce for BoardColumns {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cards,
            composer_column,
            composer_text,
            fresh_id,
            motion,
            on_open_composer,
            on_close_composer,
            on_type_composer,
            on_add_card,
            ..
        } = self;

        div()
            .look(Look::new().grid().grid_cols(4).gap_3())
            .children(COLUMNS.iter().map(|column| {
                BoardColumn::new(column, cards_in(&cards, column.id), motion)
                    .key(column.name)
                    .is_open(composer_column == Some(column.id))
                    .composer_text(composer_text.clone())
                    .when_some(fresh_id.clone(), |parent, fresh_id| {
                        parent.fresh_id(fresh_id)
                    })
                    .on_open_composer({
                        let on_open_composer = on_open_composer.clone();
                        move |event| on_open_composer.call(event)
                    })
                    .on_close_composer({
                        let on_close_composer = on_close_composer.clone();
                        move |event| on_close_composer.call(event)
                    })
                    .on_type_composer({
                        let on_type_composer = on_type_composer.clone();
                        move |event| on_type_composer.call(event)
                    })
                    .on_add_card({
                        let on_add_card = on_add_card.clone();
                        move |event| on_add_card.call(event)
                    })
            }))
    }
}

struct BoardColumn {
    key: Key,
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
}

component!(BoardColumn);

impl BoardColumn {
    #[track_caller]
    pub fn new(column: &'static Column, cards: Vec<Card>, motion: CardMotion) -> Self {
        Self {
            key: Key::here(),
            column,
            cards,
            is_open: false,
            composer_text: String::new(),
            fresh_id: None,
            motion,
            on_open_composer: Callback::new(|_| {}),
            on_close_composer: Callback::new(|_| {}),
            on_type_composer: Callback::new(|_| {}),
            on_add_card: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn composer_text(mut self, composer_text: impl Into<String>) -> Self {
        self.composer_text = composer_text.into();
        self
    }

    pub fn fresh_id(mut self, fresh_id: impl Into<String>) -> Self {
        self.fresh_id = Some(fresh_id.into());
        self
    }

    pub fn on_open_composer(mut self, on_open_composer: impl Fn(ColumnId) + 'static) -> Self {
        self.on_open_composer = Callback::new(on_open_composer);
        self
    }

    pub fn on_close_composer(mut self, on_close_composer: impl Fn(()) + 'static) -> Self {
        self.on_close_composer = Callback::new(on_close_composer);
        self
    }

    pub fn on_type_composer(mut self, on_type_composer: impl Fn(String) + 'static) -> Self {
        self.on_type_composer = Callback::new(on_type_composer);
        self
    }

    pub fn on_add_card(mut self, on_add_card: impl Fn(()) + 'static) -> Self {
        self.on_add_card = Callback::new(on_add_card);
        self
    }
}

impl RenderOnce for BoardColumn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            column,
            cards,
            is_open,
            composer_text,
            fresh_id,
            motion,
            on_open_composer,
            on_close_composer,
            on_type_composer,
            on_add_card,
            ..
        } = self;

        let is_empty = cards.is_empty();
        DropArea::new()
            .look(column_area_look())
            .id(drop_id_of(column.id, None))
            .label(column.name)
            .child(
                CardList::new(cards, motion)
                    .when_some(fresh_id, |parent, fresh_id| parent.fresh_id(fresh_id)),
            )
            .when(is_empty, |parent| {
                parent.child(div().look(empty_column_look()).child("Drop a card here"))
            })
            .children(
                QuickAdd::new(column)
                    .is_open(is_open)
                    .text(composer_text)
                    .on_open(move |event| on_open_composer.call(event))
                    .on_close(move |event| on_close_composer.call(event))
                    .on_type(move |event| on_type_composer.call(event))
                    .on_add(move |event| on_add_card.call(event))
                    .roots(window, cx),
            )
    }
}

fn lane_count_of(cards: &[Card], lane: LaneId) -> usize {
    let in_lane = cards.iter().filter(|card| card.assignee == lane);
    in_lane.count()
}

struct Lane {
    key: Key,
    lane: LaneId,
    cards: Vec<Card>,
    fresh_id: Option<String>,
    motion: CardMotion,
}

component!(Lane);

impl Lane {
    #[track_caller]
    pub fn new(cards: Vec<Card>, motion: CardMotion) -> Self {
        Self {
            key: Key::here(),
            lane: None,
            cards,
            fresh_id: None,
            motion,
        }
    }

    pub fn lane(mut self, lane: LaneId) -> Self {
        self.lane = lane;
        self
    }

    pub fn fresh_id(mut self, fresh_id: impl Into<String>) -> Self {
        self.fresh_id = Some(fresh_id.into());
        self
    }
}

impl RenderOnce for Lane {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lane,
            cards,
            fresh_id,
            motion,
            ..
        } = self;

        let lane_name = lane_name_of(lane);
        let lane_count = lane_count_of(&cards, lane);
        let cards_word = cards_word_of(lane_count);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::Region)
            .aria_label(lane_name)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_1()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(LaneMark::new().lane(lane))
                    .child(lane_name)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL)
                                    .tabular(),
                            )
                            .child(cards_word),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(4).gap_3())
                    .children(COLUMNS.iter().map(|column| {
                        DropArea::new()
                            .key(column.name)
                            .look(cell_area_look())
                            .id(drop_id_of(column.id, Some(lane)))
                            .label(format!("{}, {lane_name}", column.name))
                            .child(
                                CardList::new(cards_in_cell(&cards, column.id, lane), motion)
                                    .when_some(fresh_id.clone(), |parent, fresh_id| {
                                        parent.fresh_id(fresh_id)
                                    }),
                            )
                    })),
            )
    }
}

pub struct Swimlanes {
    key: Key,
    cards: Vec<Card>,
    fresh_id: Option<String>,
    motion: CardMotion,
}

component!(Swimlanes);

#[allow(dead_code)]
impl Swimlanes {
    #[track_caller]
    pub fn new(cards: Vec<Card>, motion: CardMotion) -> Self {
        Self {
            key: Key::here(),
            cards,
            fresh_id: None,
            motion,
        }
    }

    pub fn fresh_id(mut self, fresh_id: impl Into<String>) -> Self {
        self.fresh_id = Some(fresh_id.into());
        self
    }
}

impl RenderOnce for Swimlanes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cards,
            fresh_id,
            motion,
            ..
        } = self;

        let lanes = lanes_of(&cards);
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .children(lanes.into_iter().map(|lane| {
                Lane::new(cards.clone(), motion)
                    .key(format!("{lane:?}"))
                    .lane(lane)
                    .when_some(fresh_id.clone(), |parent, fresh_id| {
                        parent.fresh_id(fresh_id)
                    })
            }))
    }
}
