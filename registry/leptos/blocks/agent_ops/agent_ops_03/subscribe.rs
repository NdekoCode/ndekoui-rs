use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::icons::{BellIcon, CheckIcon};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::session::{Subscription, is_email};

/// `NUDGE`: motion's `x` keyframes `[0, -4, 4, 0]`.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"ease-in-out"},{"transform":"translateX(-4px)","easing":"ease-in-out"},{"transform":"translateX(4px)","easing":"ease-in-out"},{"transform":"translateX(0px)"}]"#;

/// `NUDGE_TIMING`: 0.28 seconds.
const NUDGE_TIMING: &str = r#"{"duration":280}"#;

const fn morph_state_of(subscription: Subscription) -> MorphState {
    match subscription {
        Subscription::Idle | Subscription::Invalid => MorphState::Idle,
        Subscription::Busy => MorphState::Busy,
        Subscription::Done => MorphState::Done,
    }
}

fn morph_labels() -> MorphLabels {
    MorphLabels::new("Subscribe", "Subscribing", "Subscribed")
}

fn described_by_of(is_invalid: bool, error_id: &str) -> Option<String> {
    if is_invalid {
        return Some(error_id.to_string());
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

/// The email field and its button, which morphs from asking to subscribed,
/// with the refusal under them, or the address the updates go to and a
/// way to stop them.
#[component]
pub fn Subscribe(
    #[prop(into)] email: Signal<String>,
    #[prop(into)] subscription: Signal<Subscription>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_email_change: Callback<String>,
    on_subscribe: Callback<()>,
    on_unsubscribe: Callback<()>,
) -> impl IntoView {
    let field_id = use_id();
    let error_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let field = NodeRef::<Div>::new();
    let is_invalid = Memo::new(move |_| subscription.get() == Subscription::Invalid);
    let is_done = Memo::new(move |_| subscription.get() == Subscription::Done);
    let is_locked = Signal::derive(move || {
        let is_busy = subscription.get() == Subscription::Busy;
        is_busy || is_done.get()
    });
    let described_error = error_id.clone();
    let described_by = Signal::derive(move || described_by_of(is_invalid.get(), &described_error));
    let invalid_text = move || is_invalid.get().to_string();
    let morph_state = Signal::derive(move || morph_state_of(subscription.get()));
    let button_class = Signal::derive(move || {
        let is_pressed = is_pressed.get();
        pressed_solid_of(is_pressed).to_string()
    });
    let label_for = field_id.clone();
    let updates_line = move || {
        let address = email.get();
        format!("Updates go to {address}")
    };
    // A refused address nudges the field 4px once; reduced motion keeps the
    // message only.
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_refused = email.with_untracked(|text| !is_email(text));
        let is_still = should_reduce_motion.get_untracked();
        let should_nudge = is_refused && !is_still;
        let element = field.get_untracked();
        if let Some(element) = element.filter(|_| should_nudge) {
            animate(&element, NUDGE_KEYFRAMES, NUDGE_TIMING);
        }
        on_subscribe.run(());
    };

    view! {
        <section
            aria-label="Subscribe to updates"
            class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-3 rounded-xl p-4"
        >
            <div class="flex items-start gap-3">
                <span
                    aria-hidden="true"
                    class="keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md"
                >
                    <BellIcon class="size-3.5" />
                </span>
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h2 class="text-sm font-medium">"Subscribe to updates"</h2>
                    <p class="text-muted-foreground text-xs">
                        "One email when an incident opens and one when it is resolved"
                    </p>
                </div>
            </div>
            <form
                novalidate=true
                on:submit=submit
                class="flex flex-col gap-2 @sm:flex-row @sm:items-start"
            >
                <div node_ref=field class="flex min-w-0 flex-1 flex-col">
                    <label for=label_for class="sr-only">
                        "Email for updates"
                    </label>
                    <Input
                        id=field_id
                        attr:r#type="email"
                        attr:inputmode="email"
                        attr:autocomplete="email"
                        attr:placeholder="you@company.com"
                        value=email
                        disabled=is_locked
                        attr:aria-invalid=invalid_text
                        aria_describedby=described_by
                        on_value_change=on_email_change
                    />
                </div>
                <MorphButton
                    r#type="submit"
                    state=morph_state
                    labels=morph_labels()
                    class=button_class
                />
            </form>
            <div aria-live="polite">
                <Fold open=is_invalid>
                    <p id=error_id class="text-destructive-ink text-xs">
                        "Enter an address like name@company.com"
                    </p>
                </Fold>
                <Fold open=is_done>
                    <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                        <p class="flex min-w-0 items-center gap-1.5 text-xs">
                            <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
                            <span class="truncate">{updates_line}</span>
                        </p>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=move |_| on_unsubscribe.run(())
                            class="text-muted-foreground -my-1"
                        >
                            "Unsubscribe"
                        </Button>
                    </div>
                </Fold>
            </div>
        </section>
    }
}
