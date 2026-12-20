use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// Puts the focus on the element `selector` finds in the card.
fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let found = root.query_selector(selector).ok().flatten();
    let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
    if let Some(target) = target {
        let _ = target.focus();
    }
}

/// Focuses the element `selector` finds in the card on the next frame,
/// once the page shows it.
fn focus_after_frame(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// Spending so far against the whole range of caps, with a marker where
/// the cap sits.
#[component]
fn SpendBar(spent: f64, #[prop(into)] cap: Signal<SpendCap>) -> impl IntoView {
    let spent_share = share_of_cap_range(spent);
    let fill_style = format!("transform:scaleX({})", number_text(spent_share));
    let fill_class = move || {
        let is_reached = is_cap_reached(cap.get(), spent);
        cn(&[SPEND_FILL, fill_tone_of(is_reached)])
    };
    let marker_track_style = move || {
        let cap_share = share_of_cap_range(cap.get().amount);
        let cap_percent = cap_share * 100.0;
        format!("transform:translateX({}%)", number_text(cap_percent))
    };
    let marker_class = move || cn(&[MARKER, marker_opacity_of(cap.get().is_capped)]);
    view! {
        <div aria-hidden="true" class="relative py-1">
            <div class="bg-foreground/10 h-1.5 overflow-hidden rounded-full">
                <span style=fill_style class=fill_class></span>
            </div>
            <span
                style=marker_track_style
                class="pointer-events-none absolute inset-0 transition-transform duration-150 ease-(--ease-out-strong) rtl:-scale-x-100"
            >
                <span class=marker_class></span>
            </span>
        </div>
    }
}

/// The switch, the slider and the buttons that change the cap.
#[component]
fn CapEditor(
    draft: RwSignal<SpendCap>,
    #[prop(into)] status: Signal<SaveStatus>,
    #[prop(into)] has_changes: Signal<bool>,
    #[prop(into)] on_cancel: Callback<()>,
    #[prop(into)] on_save: Callback<()>,
) -> impl IntoView {
    let is_busy = Signal::derive(move || status.get() != SaveStatus::Idle);
    let is_capped = Signal::derive(move || draft.get().is_capped);
    let is_slider_off = Signal::derive(move || !is_capped.get());
    let is_save_off = Signal::derive(move || !has_changes.get());
    let slider_value = Signal::derive(move || vec![draft.get().amount]);
    let thumb_labels = vec!["Monthly cap".to_string()];
    let cap_aria_text =
        Callback::new(|(_, value, _): (String, f64, usize)| cap_aria_text_of(value));
    let thumb_content = move |_index: usize| {
        let text = move || format_whole_money(draft.get().amount);
        view! { <SliderThumbValue>{text}</SliderThumbValue> }.into_any()
    };
    let change_amount = move |values: Vec<f64>| {
        let Some(amount) = values.first().copied() else {
            return;
        };
        draft.update(|draft| draft.amount = amount);
    };
    let change_capped = move |is_capped: bool| {
        draft.update(|draft| draft.is_capped = is_capped);
    };
    let lowest = format_whole_money(CAP_BOUNDS.min);
    let highest = format_whole_money(CAP_BOUNDS.max);
    view! {
        <div class="flex flex-col gap-4 pt-5">
            <label class="flex cursor-pointer items-center justify-between gap-3 text-[13px]">
                "Stop on-demand charges at a monthly cap"
                <Switch checked=is_capped on_checked_change=change_capped />
            </label>
            <div class="flex flex-col gap-1">
                <Slider
                    value=slider_value
                    min=CAP_BOUNDS.min
                    max=CAP_BOUNDS.max
                    step=CAP_BOUNDS.step
                    disabled=is_slider_off
                    thumb_labels=thumb_labels
                    get_aria_value_text=cap_aria_text
                    thumb_content=thumb_content
                    on_value_change=change_amount
                />
                <div class="text-muted-foreground flex justify-between text-xs tabular-nums">
                    <span>{lowest}</span>
                    <span>{highest}</span>
                </div>
            </div>
            <div class="flex items-center justify-end gap-2">
                <Button
                    variant=ButtonVariant::Ghost
                    disabled=is_busy
                    on_click=move |_| on_cancel.run(())
                >
                    "Cancel"
                </Button>
                <SaveButton
                    status=status
                    idle_label="Save cap"
                    disabled=is_save_off
                    on_save=on_save
                />
            </div>
        </div>
    }
}

fn no_cap_word() -> WordRollWord {
    WordRollWord::node("no-cap", "No cap", || {
        view! { <span class="font-medium">"No cap"</span> }
    })
}

/// The amount keeps its slot while it changes, so a new cap rolls its
/// digits and only a switch rolls the words.
fn cap_words_of(cap: SpendCap, amount: Signal<f64>) -> Vec<WordRollWord> {
    if !cap.is_capped {
        return vec![no_cap_word()];
    }
    let text = format_whole_money(cap.amount);
    let amount_word = WordRollWord::node("amount", text, move || {
        view! {
            <MotionNumber
                value=amount
                locale=MONEY_LOCALE
                format=WHOLE_MONEY_FORMAT
                class="font-medium"
            />
        }
    });
    vec![amount_word, "a".into(), "month".into()]
}

#[component]
fn CapFigure(#[prop(into)] cap: Signal<SpendCap>) -> impl IntoView {
    let amount = Signal::derive(move || cap.get().amount);
    let words = Signal::derive(move || cap_words_of(cap.get(), amount));
    view! { <WordRoll words=words /> }
}

/// What is spent on demand against the cap, with a button that opens an
/// editor to change the cap: a switch, a slider and a save that confirms.
#[component]
pub fn SpendCapCard(
    #[prop(into)] cap: Signal<SpendCap>,
    spent: f64,
    #[prop(into)] on_cap_change: Callback<SpendCap>,
) -> impl IntoView {
    let is_editing = RwSignal::new(false);
    let draft = RwSignal::new(cap.get_untracked());
    let status = RwSignal::new(SaveStatus::Idle);
    let root = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let height_presence = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let shown_cap = Signal::derive(move || shown_cap_of(is_editing.get(), draft.get(), cap.get()));
    let is_reached = Signal::derive(move || is_cap_reached(shown_cap.get(), spent));
    let has_changes = Signal::derive(move || !same_cap(draft.get(), cap.get()));
    let is_change_shown = Signal::derive(move || !is_editing.get());
    let change_presence = use_presence(is_change_shown, FADE_PRESENCE);
    let reached_presence = use_presence(is_reached, height_presence);
    let editor_presence = use_presence(is_editing, EDITOR_PRESENCE);
    // Effects run after mount, and never on the server. A change of the
    // draft while it saves starts the wait again, as React's effect does.
    Effect::new(move |_| {
        let current = status.get();
        let current_draft = draft.get();
        if current == SaveStatus::Idle {
            return;
        }
        let advance = move || {
            if current == SaveStatus::Saving {
                on_cap_change.run(current_draft);
                status.set(SaveStatus::Saved);
                return;
            }
            status.set(SaveStatus::Idle);
            is_editing.set(false);
            focus_after_frame(root, CHANGE_BUTTON);
        };
        let delay = delay_of(current);
        let timer = start_timeout(advance, delay);
        on_cleanup(move || timer.clear());
    });
    let start_editing = move |_: ev::MouseEvent| {
        draft.set(cap.get_untracked());
        is_editing.set(true);
        focus_after_frame(root, EDITOR_CONTROL);
    };
    let cancel = Callback::new(move |()| {
        is_editing.set(false);
        draft.set(cap.get_untracked());
        focus_after_frame(root, CHANGE_BUTTON);
    });
    let save = Callback::new(move |()| status.set(SaveStatus::Saving));
    let status_signal = Signal::from(status);
    let lead = format!(
        "Use beyond the plan, added to the invoice of {}",
        PLAN.renews_on
    );
    view! {
        <div node_ref=root class="flex flex-col gap-4">
            <div class="flex flex-wrap items-start justify-between gap-x-4 gap-y-2">
                <div class="flex flex-col gap-0.5">
                    <h2 class="text-sm font-medium">"On-demand spending"</h2>
                    <p class="text-muted-foreground text-xs text-pretty">{lead}</p>
                </div>
                <Show when=move || change_presence.is_mounted()>
                    <div style=move || change_presence.style() node_ref=change_presence.node()>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=start_editing
                        >
                            "Change cap"
                        </Button>
                    </div>
                </Show>
            </div>
            <SpendBar spent=spent cap=shown_cap />
            <div class="flex flex-wrap justify-between gap-x-4 gap-y-1 text-[13px]">
                <span class="text-muted-foreground">
                    <MotionNumber
                        value=spent
                        locale=MONEY_LOCALE
                        format=MONEY_FORMAT
                        class="text-foreground font-medium"
                    />
                    " spent so far"
                </span>
                <span class="text-muted-foreground">"Cap: " <CapFigure cap=cap /></span>
            </div>
            <AnimatedSize>
                <Show when=move || reached_presence.is_mounted()>
                    <p
                        class="text-warning-foreground overflow-hidden text-xs text-pretty"
                        style=move || reached_presence.style()
                        node_ref=reached_presence.node()
                    >
                        <span class="block pb-1">
                            "The cap is at or below what is already spent. Runs over the plan and new guest viewers pause until "
                            {PLAN.renews_on}
                            "."
                        </span>
                    </p>
                </Show>
                <Show when=move || editor_presence.is_mounted()>
                    <div style=move || editor_presence.style() node_ref=editor_presence.node()>
                        <CapEditor
                            draft=draft
                            status=status_signal
                            has_changes=has_changes
                            on_cancel=cancel
                            on_save=save
                        />
                    </div>
                </Show>
            </AnimatedSize>
        </div>
    }
    .into_any()
}
