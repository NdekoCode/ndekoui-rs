use leptos::ev;
use leptos::html::P;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::{ControlSize, FOCUS_RING};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::session::{NotifyState, NotifyStatus};

const EDIT_LINK: &str =
    "text-primary-ink mt-1 rounded-sm text-xs font-medium underline-offset-4 hover:underline";

/// `NUDGE`: motion's `x` keyframes, played once over 0.32 seconds.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"ease-in-out"},{"transform":"translateX(-4px)","easing":"ease-in-out"},{"transform":"translateX(4px)","easing":"ease-in-out"},{"transform":"translateX(-2px)","easing":"ease-in-out"},{"transform":"translateX(0px)"}]"#;

const NUDGE_TIMING: &str = r#"{"duration":320}"#;

/// The hint's `initial` look, `{ x: 0 }`.
const STILL_STYLE: &str = "transform:none";

const fn submit_state_of(status: NotifyStatus) -> MorphState {
    match status {
        NotifyStatus::Idle => MorphState::Idle,
        NotifyStatus::Saving => MorphState::Busy,
        NotifyStatus::Confirmed => MorphState::Done,
    }
}

fn submit_labels() -> MorphLabels {
    MorphLabels::new("Notify me", "Saving", "Saved")
}

fn described_by_of(has_error: bool, hint_id: &str) -> Option<String> {
    if has_error {
        return Some(hint_id.to_string());
    }
    None
}

/// `element.animate(keyframes, options)`, both written as JSON.
fn animate(element: &Element, keyframes: &str, options: &str) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(element, &keyframes, &options);
}

/// The reason shakes its head once each time an address is refused.
fn use_nudge_on_refusal(refusals: Memo<i32>) -> NodeRef<P> {
    let hint = NodeRef::<P>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let seen_refusals = StoredValue::new(refusals.get_untracked());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let count = refusals.get();
        let is_still = should_reduce_motion.get_untracked();
        let seen = seen_refusals.get_value();
        seen_refusals.set_value(count);
        let is_new_refusal = count > seen;
        if !is_new_refusal || is_still {
            return;
        }
        let Some(element) = hint.get_untracked() else {
            return;
        };
        animate(&element, NUDGE_KEYFRAMES, NUDGE_TIMING);
    });
    hint
}

/// The form that asks for an address, then the message that it is on the list.
#[component]
pub fn NotifyForm(
    #[prop(into)] state: Signal<NotifyState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] on_type: Callback<String>,
    #[prop(into)] on_submit: Callback<()>,
    #[prop(into)] on_edit: Callback<()>,
) -> impl IntoView {
    let field_id = use_id();
    let hint_id = use_id();
    let status = Memo::new(move |_| state.with(|state| state.status));
    let error = Memo::new(move |_| state.with(|state| state.error));
    let refusals = Memo::new(move |_| state.with(|state| state.refusals));
    let email = Signal::derive(move || state.with(|state| state.email.clone()));
    let is_confirmed = Memo::new(move |_| status.get() == NotifyStatus::Confirmed);
    let is_saving = Memo::new(move |_| status.get() == NotifyStatus::Saving);
    let has_error = Memo::new(move |_| error.with(Option::is_some));
    let hint = use_nudge_on_refusal(refusals);
    let submit_state = Signal::derive(move || submit_state_of(status.get()));
    let submit_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("notify");
        pressed_solid_of(is_pressed).to_string()
    });
    let described_hint = hint_id.clone();
    // Shared with the reason, which the form builds again each time it shows.
    let hint_key = StoredValue::new(hint_id);
    let described_by = Signal::derive(move || described_by_of(has_error.get(), &described_hint));
    let invalid_value = move || has_error.get().to_string();
    let error_text = move || error.get().unwrap_or_default();
    let address = move || state.with(|state| state.email.trim().to_string());
    let label_for = field_id.clone();
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_submit.run(());
    };
    let done_class = cn(&["rounded-sm text-sm font-medium", FOCUS_RING]);
    let edit_class = cn(&[EDIT_LINK, FOCUS_RING]);
    view! {
        <AnimatedSize>
            <Show when=move || !is_confirmed.get()>
                <form novalidate=true on:submit=submit class="flex flex-col gap-2.5">
                    <label for=label_for.clone() class="text-[13px] font-medium">
                        "Email me when booking opens again"
                    </label>
                    <div class="flex flex-col gap-2 @sm:flex-row">
                        <Input
                            id=field_id.clone()
                            attr:data-notify-field="true"
                            attr:r#type="email"
                            attr:inputmode="email"
                            attr:autocomplete="email"
                            attr:spellcheck="false"
                            attr:placeholder="you@clinic.com"
                            value=email
                            attr:readonly=move || is_saving.get()
                            attr:aria-invalid=invalid_value
                            aria_describedby=described_by
                            on_value_change=on_type
                            size=ControlSize::Lg
                            class="@sm:flex-1"
                        />
                        <MorphButton
                            r#type="submit"
                            size=ButtonSize::Lg
                            state=submit_state
                            labels=submit_labels()
                            class=submit_class
                        />
                    </div>
                    <Show
                        when=move || has_error.get()
                        fallback=|| {
                            view! {
                                <p class="text-muted-foreground text-xs">
                                    "One email, then the address is deleted."
                                </p>
                            }
                        }
                    >
                        <p
                            id=hint_key.get_value()
                            node_ref=hint
                            style=STILL_STYLE
                            class="text-destructive-ink text-xs"
                        >
                            {error_text}
                        </p>
                    </Show>
                </form>
            </Show>
            <Show when=move || is_confirmed.get()>
                <div class="flex items-start gap-2.5 transition-opacity duration-200 starting:opacity-0">
                    <DrawnCheck
                        tone=DrawnCheckTone::Success
                        entrance=DrawnCheckEntrance::Draw
                        pace=DrawnCheckPace::Calm
                        class="mt-px"
                    />
                    <div class="flex min-w-0 flex-col items-start gap-1">
                        <p data-notify-done="true" tabindex="-1" class=done_class.clone()>
                            "You are on the list"
                        </p>
                        <p class="text-muted-foreground text-[13px] text-pretty">
                            "We will email "
                            <span class="text-foreground font-medium break-all">{address}</span>
                            " once, when booking opens again."
                        </p>
                        <button
                            type="button"
                            on:click=move |_| on_edit.run(())
                            class=edit_class.clone()
                        >
                            "Use another address"
                        </button>
                    </div>
                </div>
            </Show>
        </AnimatedSize>
    }
}
