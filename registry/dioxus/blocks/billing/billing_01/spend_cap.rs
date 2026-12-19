use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

/// The editor fades in when it opens and goes at once when it closes: it
/// sits outside any `AnimatePresence`.
const EDITOR_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

const SPEND_FILL: &str =
    "block h-full origin-left rounded-full transition-colors duration-150 rtl:origin-right";

const MARKER: &str = "bg-foreground absolute top-0 left-0 h-3.5 w-0.5 -translate-x-1/2 rounded-full transition-opacity duration-150";

/// Change cap: the first button of the card's header.
const CHANGE_BUTTON: &str = ":scope > div:first-child button";

/// The first control of the editor, as React's `editorRef` finds it.
const EDITOR_CONTROL: &str = ":scope > [data-slot=\"animated-size\"] :is(button, input)";

/// On the next frame, once the page shows it, focuses the element the
/// selector finds in the card marked `mark`.
const FOCUS_IN_CARD: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const card = document.querySelector(`[data-spend-cap="${mark}"]`);
  card?.querySelector(selector)?.focus();
});
"#;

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

fn fill_tone_of(is_reached: bool) -> &'static str {
    if is_reached {
        return "bg-warning";
    }
    "bg-primary"
}

fn marker_opacity_of(is_capped: bool) -> &'static str {
    if is_capped {
        return "opacity-100";
    }
    "opacity-0"
}

fn shown_cap_of(is_editing: bool, draft: SpendCap, cap: SpendCap) -> SpendCap {
    if is_editing {
        return draft;
    }
    cap
}

/// The card's mark, once it is in the page, so the server render matches
/// React's.
fn card_mark_of(is_mounted: bool, card_id: &str) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(card_id.to_string())
}

fn focus_after_frame(card_id: &str, selector: &str) {
    let script = document::eval(FOCUS_IN_CARD);
    let _ = script.send((card_id.to_string(), selector.to_string()));
}

fn set_amount(mut draft: Signal<SpendCap>, amount: f64) {
    draft.with_mut(|draft| draft.amount = amount);
}

fn set_capped(mut draft: Signal<SpendCap>, is_capped: bool) {
    draft.with_mut(|draft| draft.is_capped = is_capped);
}

/// Moves a save on: a save that ran hands the draft over and holds Saved,
/// a save that held closes the editor and gives the focus back to Change
/// cap.
fn advance(
    current: SaveStatus,
    draft: SpendCap,
    on_cap_change: EventHandler<SpendCap>,
    mut status: Signal<SaveStatus>,
    mut is_editing: Signal<bool>,
    card_id: &str,
) {
    if current == SaveStatus::Saving {
        on_cap_change.call(draft);
        status.set(SaveStatus::Saved);
        return;
    }
    status.set(SaveStatus::Idle);
    is_editing.set(false);
    focus_after_frame(card_id, CHANGE_BUTTON);
}

/// Spending so far against the whole range of caps, with a marker where
/// the cap sits.
#[component]
fn SpendBar(spent: f64, cap: SpendCap) -> Element {
    let is_reached = is_cap_reached(cap, spent);
    let spent_share = share_of_cap_range(spent);
    let cap_share = share_of_cap_range(cap.amount);
    let cap_percent = cap_share * 100.0;
    let fill_style = format!("transform:scaleX({})", number_text(spent_share));
    let marker_track_style = format!("transform:translateX({}%)", number_text(cap_percent));
    let fill_class = cn(&[SPEND_FILL, fill_tone_of(is_reached)]);
    let marker_class = cn(&[MARKER, marker_opacity_of(cap.is_capped)]);
    rsx! {
        div { aria_hidden: "true", class: "relative py-1",
            div { class: "bg-foreground/10 h-1.5 overflow-hidden rounded-full",
                span { style: fill_style, class: fill_class }
            }
            span {
                style: marker_track_style,
                class: "pointer-events-none absolute inset-0 transition-transform duration-150 ease-(--ease-out-strong) rtl:-scale-x-100",
                span { class: marker_class }
            }
        }
    }
}

/// The switch, the slider and the buttons that change the cap.
#[component]
fn CapEditor(
    draft: Signal<SpendCap>,
    status: SaveStatus,
    has_changes: bool,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<()>,
) -> Element {
    let is_busy = status != SaveStatus::Idle;
    let current = draft();
    let is_slider_off = !current.is_capped;
    let cap_aria_text = use_callback(|(_, value, _): (String, f64, usize)| cap_aria_text_of(value));
    let thumb_content = move |_index: usize| {
        let amount = format_whole_money(draft().amount);
        rsx! {
            SliderThumbValue { "{amount}" }
        }
    };
    let change_amount = move |values: Vec<f64>| {
        let Some(amount) = values.first().copied() else {
            return;
        };
        set_amount(draft, amount);
    };
    let lowest = format_whole_money(CAP_BOUNDS.min);
    let highest = format_whole_money(CAP_BOUNDS.max);
    rsx! {
        div { class: "flex flex-col gap-4 pt-5",
            label { class: "flex cursor-pointer items-center justify-between gap-3 text-[13px]",
                "Stop on-demand charges at a monthly cap"
                Switch {
                    checked: current.is_capped,
                    on_checked_change: move |is_capped: bool| set_capped(draft, is_capped),
                }
            }
            div { class: "flex flex-col gap-1",
                Slider {
                    value: vec![current.amount],
                    min: CAP_BOUNDS.min,
                    max: CAP_BOUNDS.max,
                    step: CAP_BOUNDS.step,
                    disabled: is_slider_off,
                    thumb_labels: vec!["Monthly cap".to_string()],
                    get_aria_value_text: cap_aria_text,
                    thumb_content,
                    on_value_change: change_amount,
                }
                div { class: "text-muted-foreground flex justify-between text-xs tabular-nums",
                    span { "{lowest}" }
                    span { "{highest}" }
                }
            }
            div { class: "flex items-center justify-end gap-2",
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: is_busy,
                    onclick: move |_| on_cancel.call(()),
                    "Cancel"
                }
                SaveButton {
                    status,
                    idle_label: "Save cap",
                    disabled: !has_changes,
                    on_save,
                }
            }
        }
    }
}

fn no_cap_word() -> WordRollWord {
    let node = rsx! {
        span { class: "font-medium", "No cap" }
    };
    WordRollWord::node("no-cap", "No cap", node)
}

/// The amount keeps its slot while it changes, so a new cap rolls its
/// digits and only a switch rolls the words.
fn cap_words_of(cap: SpendCap) -> Vec<WordRollWord> {
    if !cap.is_capped {
        return vec![no_cap_word()];
    }
    let text = format_whole_money(cap.amount);
    let node = rsx! {
        MotionNumber {
            value: cap.amount,
            locale: MONEY_LOCALE,
            format: WHOLE_MONEY_FORMAT,
            class: "font-medium",
        }
    };
    let amount_word = WordRollWord::node("amount", text, node);
    vec![amount_word, "a".into(), "month".into()]
}

#[component]
fn CapFigure(cap: SpendCap) -> Element {
    let words = cap_words_of(cap);
    rsx! {
        WordRoll { words }
    }
}

/// What is spent on demand against the cap, with a button that opens an
/// editor to change the cap: a switch, a slider and a save that confirms.
#[component]
pub fn SpendCapCard(cap: SpendCap, spent: f64, on_cap_change: EventHandler<SpendCap>) -> Element {
    let mut is_editing = use_signal(|| false);
    let mut draft = use_signal(|| cap);
    let mut status = use_signal(|| SaveStatus::Idle);
    let mut is_card_mounted = use_signal(|| false);
    let card_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let height_presence = height_presence_of(should_reduce_motion());
    let editing = is_editing();
    let draft_value = draft();
    let shown_cap = shown_cap_of(editing, draft_value, cap);
    let is_reached = is_cap_reached(shown_cap, spent);
    let has_changes = !same_cap(draft_value, cap);
    let change_presence = use_presence(!editing, FADE_PRESENCE);
    let reached_presence = use_presence(is_reached, height_presence);
    let editor_presence = use_presence(editing, EDITOR_PRESENCE);
    let card_mark = card_mark_of(is_card_mounted(), &card_id);
    let effect_card_id = card_id.clone();
    // Effects run once the page has the render, and never on the server. A
    // change of the draft while it saves starts the wait again, as React's
    // effect does.
    use_cleanup_effect(move || {
        let current = status();
        let current_draft = draft();
        if current == SaveStatus::Idle {
            return;
        }
        let delay = delay_of(current);
        let advance_card_id = effect_card_id.clone();
        let next = move || {
            advance(
                current,
                current_draft,
                on_cap_change,
                status,
                is_editing,
                &advance_card_id,
            );
        };
        let timer = start_timeout(next, delay);
        on_cleanup(move || timer.clear());
    });
    let start_card_id = card_id.clone();
    let start_editing = move |_: MouseEvent| {
        draft.set(cap);
        is_editing.set(true);
        focus_after_frame(&start_card_id, EDITOR_CONTROL);
    };
    let cancel = move |()| {
        is_editing.set(false);
        draft.set(cap);
        focus_after_frame(&card_id, CHANGE_BUTTON);
    };
    let save = move |()| status.set(SaveStatus::Saving);
    rsx! {
        div {
            class: "flex flex-col gap-4",
            "data-spend-cap": card_mark,
            onmounted: move |_| is_card_mounted.set(true),
            div { class: "flex flex-wrap items-start justify-between gap-x-4 gap-y-2",
                div { class: "flex flex-col gap-0.5",
                    h2 { class: "text-sm font-medium", "On-demand spending" }
                    p { class: "text-muted-foreground text-xs text-pretty",
                        "Use beyond the plan, added to the invoice of {PLAN.renews_on}"
                    }
                }
                if change_presence.is_mounted() {
                    div {
                        style: change_presence.style(),
                        "data-ndekoui-presence": change_presence.mark(),
                        onmounted: move |event| change_presence.on_mounted(event),
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: start_editing,
                            "Change cap"
                        }
                    }
                }
            }
            SpendBar { spent, cap: shown_cap }
            div { class: "flex flex-wrap justify-between gap-x-4 gap-y-1 text-[13px]",
                span { class: "text-muted-foreground",
                    MotionNumber {
                        value: spent,
                        locale: MONEY_LOCALE,
                        format: MONEY_FORMAT,
                        class: "text-foreground font-medium",
                    }
                    " spent so far"
                }
                span { class: "text-muted-foreground",
                    "Cap: "
                    CapFigure { cap }
                }
            }
            AnimatedSize {
                if reached_presence.is_mounted() {
                    p {
                        class: "text-warning-foreground overflow-hidden text-xs text-pretty",
                        style: reached_presence.style(),
                        "data-ndekoui-presence": reached_presence.mark(),
                        onmounted: move |event| reached_presence.on_mounted(event),
                        span { class: "block pb-1",
                            "The cap is at or below what is already spent. Runs over the plan and new guest viewers pause until {PLAN.renews_on}."
                        }
                    }
                }
                if editor_presence.is_mounted() {
                    div {
                        style: editor_presence.style(),
                        "data-ndekoui-presence": editor_presence.mark(),
                        onmounted: move |event| editor_presence.on_mounted(event),
                        CapEditor {
                            draft,
                            status: status(),
                            has_changes,
                            on_cancel: cancel,
                            on_save: save,
                        }
                    }
                }
            }
        }
    }
}
