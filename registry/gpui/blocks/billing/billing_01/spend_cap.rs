use gpui::ClickEvent;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::motion::{CubicBezier, Length, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::slider::{Slider, SliderThumbValue};
use crate::components::ui::switch::Switch;

use super::billing_model::{
    MONEY_FORMAT, MONEY_LOCALE, SpendCap, WHOLE_MONEY_FORMAT, format_whole_money, is_cap_reached,
    same_cap, share_of_cap_range,
};
use super::data::{CAP_BOUNDS, PLAN};
use super::save_button::{SaveButton, SaveStatus};

const SAVING_MS: u64 = 700;

const SAVED_HOLD_MS: u64 = 900;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const COLLAPSED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: COLLAPSED,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: COLLAPSED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const EDITOR_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

fn spend_fill_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn marker_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .absolute()
        .top_0()
        .left_0()
        .h_3p5()
        .w_0p5()
        .translate_x(relative(-0.5))
        .rounded_full()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

const CHANGE_BUTTON: &str = "[data-cap-change]";

const EDITOR_CONTROL: &str = "[data-cap-control]";

fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

fn delay_of(status: SaveStatus) -> u64 {
    if status == SaveStatus::Saving {
        return SAVING_MS;
    }
    SAVED_HOLD_MS
}

fn cap_aria_text_of(value: f64) -> String {
    let amount = format_whole_money(value);
    format!("{amount} a month")
}

fn fill_tone_of(is_reached: bool) -> Look {
    if is_reached {
        return Look::new().bg(theme().warning);
    }
    Look::new().bg(theme().primary)
}

fn marker_opacity_of(is_capped: bool) -> Look {
    if is_capped {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn shown_cap_of(is_editing: bool, draft: SpendCap, cap: SpendCap) -> SpendCap {
    if is_editing {
        return draft;
    }
    cap
}

fn focus_after_frame(selector: &str) {
    page::focus_on(selector);
}

fn set_amount(draft: Signal<SpendCap>, amount: f64) {
    draft.with_mut(|draft| draft.amount = amount);
}

fn set_capped(draft: Signal<SpendCap>, is_capped: bool) {
    draft.with_mut(|draft| draft.is_capped = is_capped);
}

fn advance(
    current: SaveStatus,
    draft: SpendCap,
    on_cap_change: EventHandler<SpendCap>,
    status: Signal<SaveStatus>,
    is_editing: Signal<bool>,
) {
    if current == SaveStatus::Saving {
        on_cap_change.call(draft);
        status.set(SaveStatus::Saved);
        return;
    }
    status.set(SaveStatus::Idle);
    is_editing.set(false);
    focus_after_frame(CHANGE_BUTTON);
}

struct SpendBar {
    key: Key,
    spent: f64,
    cap: SpendCap,
}

component!(SpendBar);

impl SpendBar {
    #[track_caller]
    pub fn new(cap: SpendCap) -> Self {
        Self {
            key: Key::here(),
            spent: 0.0,
            cap,
        }
    }

    pub fn spent(mut self, spent: f64) -> Self {
        self.spent = spent;
        self
    }
}

impl RenderOnce for SpendBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { spent, cap, .. } = self;

        let is_reached = is_cap_reached(cap, spent);
        let spent_share = share_of_cap_range(spent);
        let cap_share = share_of_cap_range(cap.amount);
        let fill_style = Look::new().scale_x(spent_share as f32);
        let marker_track_style = Look::new().translate_x(relative(cap_share as f32));
        let fill_look = cn([spend_fill_look(), fill_tone_of(is_reached)]);
        let own_marker_look = cn([marker_look(), marker_opacity_of(cap.is_capped)]);
        div()
            .look(Look::new().relative().py_1())
            .data("aria-hidden", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.1))
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .child(div().look(cn([fill_style, fill_look]))),
            )
            .child(
                div()
                    .look(cn([
                        marker_track_style,
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .inset_0()
                            .transition(Moves::MOVE, 150, Curve::OutStrong),
                    ]))
                    .child(div().look(own_marker_look)),
            )
    }
}

struct CapEditor {
    key: Key,
    draft: Signal<SpendCap>,
    status: SaveStatus,
    has_changes: bool,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<()>,
}

component!(CapEditor);

impl CapEditor {
    #[track_caller]
    pub fn new(draft: Signal<SpendCap>, status: SaveStatus) -> Self {
        Self {
            key: Key::here(),
            draft,
            status,
            has_changes: false,
            on_cancel: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn has_changes(mut self, has_changes: bool) -> Self {
        self.has_changes = has_changes;
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for CapEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            draft,
            status,
            has_changes,
            on_cancel,
            on_save,
            ..
        } = self;

        let is_busy = status != SaveStatus::Idle;
        let current = draft();
        let is_slider_off = !current.is_capped;
        let cap_aria_text = use_callback(window, cx, |(_, value, _): (String, f64, usize)| {
            cap_aria_text_of(value)
        });
        let thumb_content = {
            let draft = draft.clone();
            move |_index: usize| {
                let amount = format_whole_money(draft().amount);
                SliderThumbValue::new().child(amount).into_any_element()
            }
        };
        let change_amount = {
            let draft = draft.clone();
            move |values: Vec<f64>| {
                let Some(amount) = values.first().copied() else {
                    return;
                };
                set_amount(draft, amount);
            }
        };
        let lowest = format_whole_money(CAP_BOUNDS.min);
        let highest = format_whole_money(CAP_BOUNDS.max);
        div()
            .look(Look::new().flex().flex_col().gap_4().pt_5())
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .cursor_pointer()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .text_size(px(13.0)),
                    )
                    .child("Stop on-demand charges at a monthly cap")
                    .child(
                        Switch::new()
                            .data("cap-control", true)
                            .checked(current.is_capped)
                            .on_checked_change(move |is_capped: bool| set_capped(draft, is_capped)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        Slider::new()
                            .value(vec![current.amount])
                            .min(CAP_BOUNDS.min)
                            .max(CAP_BOUNDS.max)
                            .step(CAP_BOUNDS.step)
                            .disabled(is_slider_off)
                            .thumb_labels(vec!["Monthly cap".to_string()])
                            .get_aria_value_text(Callback::new(move |event| {
                                cap_aria_text.call(event)
                            }))
                            .thumb_content(Callback::new(thumb_content))
                            .on_value_change(change_amount),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(div().child(lowest))
                            .child(div().child(highest)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_end().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .disabled(is_busy)
                            .on_click(move |_| on_cancel.call(()))
                            .child("Cancel"),
                    )
                    .child(
                        SaveButton::new(status)
                            .idle_label("Save cap")
                            .disabled(!has_changes)
                            .on_save(move |event| on_save.call(event)),
                    ),
            )
    }
}

fn no_cap_word() -> WordRollWord {
    let node = div()
        .look(Look::new().font_weight(FontWeight::MEDIUM))
        .child("No cap")
        .into_any_element();
    WordRollWord::node("no-cap", "No cap", node)
}

fn cap_words_of(cap: SpendCap) -> Vec<WordRollWord> {
    if !cap.is_capped {
        return vec![no_cap_word()];
    }
    let text = format_whole_money(cap.amount);
    let node = MotionNumber::new()
        .look(Look::new().font_weight(FontWeight::MEDIUM))
        .value(cap.amount)
        .locale(MONEY_LOCALE)
        .format(WHOLE_MONEY_FORMAT)
        .into_any_element();
    let amount_word = WordRollWord::node("amount", text, node);
    vec![amount_word, "a".into(), "month".into()]
}

struct CapFigure {
    key: Key,
    cap: SpendCap,
}

component!(CapFigure);

impl CapFigure {
    #[track_caller]
    pub fn new(cap: SpendCap) -> Self {
        Self {
            key: Key::here(),
            cap,
        }
    }
}

impl RenderOnce for CapFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { cap, .. } = self;

        let words = cap_words_of(cap);
        WordRoll::new().words(words)
    }
}

pub struct SpendCapCard {
    key: Key,
    cap: SpendCap,
    spent: f64,
    on_cap_change: EventHandler<SpendCap>,
}

component!(SpendCapCard);

#[allow(dead_code)]
impl SpendCapCard {
    #[track_caller]
    pub fn new(cap: SpendCap) -> Self {
        Self {
            key: Key::here(),
            cap,
            spent: 0.0,
            on_cap_change: Callback::new(|_| {}),
        }
    }

    pub fn spent(mut self, spent: f64) -> Self {
        self.spent = spent;
        self
    }

    pub fn on_cap_change(mut self, on_cap_change: impl Fn(SpendCap) + 'static) -> Self {
        self.on_cap_change = Callback::new(on_cap_change);
        self
    }
}

impl RenderOnce for SpendCapCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            cap,
            spent,
            on_cap_change,
            ..
        } = self;

        let is_editing = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, || cap);
        let status = use_signal(window, cx, || SaveStatus::Idle);
        let is_card_mounted = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let height_presence = height_presence_of(should_reduce_motion());
        let editing = is_editing();
        let draft_value = draft();
        let shown_cap = shown_cap_of(editing, draft_value, cap);
        let is_reached = is_cap_reached(shown_cap, spent);
        let has_changes = !same_cap(draft_value, cap);
        let change_presence = use_presence(window, cx, !editing, FADE_PRESENCE);
        let reached_presence = use_presence(window, cx, is_reached, height_presence);
        let editor_presence = use_presence(window, cx, editing, EDITOR_PRESENCE);
        use_cleanup_effect(window, cx, {
            let draft = draft.clone();
            let is_editing = is_editing.clone();
            let status = status.clone();
            move || {
                let current = status();
                let current_draft = draft();
                if current == SaveStatus::Idle {
                    return;
                }
                let delay = delay_of(current);
                let next = {
                    let is_editing = is_editing.clone();
                    let on_cap_change = on_cap_change.clone();
                    let status = status.clone();
                    move || {
                        advance(
                            current,
                            current_draft,
                            on_cap_change.clone(),
                            status,
                            is_editing,
                        );
                    }
                };
                let timer = start_timeout(next, delay);
                on_cleanup(move || timer.clear());
            }
        });
        let start_editing = {
            let cap = cap.clone();
            let draft = draft.clone();
            let is_editing = is_editing.clone();
            move |_: ClickEvent| {
                draft.set(cap);
                is_editing.set(true);
                focus_after_frame(EDITOR_CONTROL);
            }
        };
        let cancel = {
            let cap = cap.clone();
            let draft = draft.clone();
            move |()| {
                is_editing.set(false);
                draft.set(cap);
                focus_after_frame(CHANGE_BUTTON);
            }
        };
        let save = {
            let status = status.clone();
            move |()| status.set(SaveStatus::Saving)
        };
        html::tag()
            .look(Look::new().flex().flex_col().gap_4())
            .on_mounted(move |_| is_card_mounted.set(true))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("On-demand spending"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        format!(
                                            "Use beyond the plan, added to the invoice of {}", PLAN
                                            .renews_on
                                        ),
                                    ),
                            ),
                    )
                    .when(
                        change_presence.is_mounted(),
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(change_presence.look())
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .data("cap-change", true)
                                                .on_click(start_editing)
                                                .child("Change cap"),
                                        )
                                        .carried(change_presence),
                                )
                        },
                    ),
            )
            .child(SpendBar::new(shown_cap).spent(spent))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_1()
                            .text_size(px(13.0)),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .value(spent)
                                    .locale(MONEY_LOCALE)
                                    .format(MONEY_FORMAT),
                            )
                            .child(" spent so far"),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Cap: ")
                            .child(CapFigure::new(cap)),
                    ),
            )
            .child(
                AnimatedSize::new()
                    .when(
                        reached_presence.is_mounted(),
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            cn([
                                                Look::new()
                                                    .text_color(theme().warning_foreground)
                                                    .overflow_hidden()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                                reached_presence.look(),
                                            ]),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().block().pb_1())
                                                .child(
                                                    format!(
                                                        "The cap is at or below what is already spent. Runs over the plan and new guest viewers pause until {}.",
                                                        PLAN.renews_on
                                                    ),
                                                ),
                                        )
                                        .carried(reached_presence),
                                )
                        },
                    )
                    .when(
                        editor_presence.is_mounted(),
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(editor_presence.look())
                                        .child(
                                            CapEditor::new(draft, status())
                                                .has_changes(has_changes)
                                                .on_cancel(cancel)
                                                .on_save(save),
                                        )
                                        .carried(editor_presence),
                                )
                        },
                    ),
            )
    }
}
