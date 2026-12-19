use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::icons::ArrowRightIcon;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::SECTION;
use super::session::FormStatus;

/// `NUDGE`: motion's `x` keyframes, played once over 0.3 seconds.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"ease-in-out"},{"transform":"translateX(-4px)","easing":"ease-in-out"},{"transform":"translateX(4px)","easing":"ease-in-out"},{"transform":"translateX(-2px)","easing":"ease-in-out"},{"transform":"translateX(0px)"}]"#;

const NUDGE_TIMING: &str = r#"{"duration":300}"#;

const fn morph_state_of(form: FormStatus) -> MorphState {
    match form {
        FormStatus::Sending => MorphState::Busy,
        FormStatus::Sent => MorphState::Done,
        FormStatus::Idle | FormStatus::Invalid => MorphState::Idle,
    }
}

fn morph_labels() -> MorphLabels {
    MorphLabels::new("Get started", "Sending", "Sent")
}

fn described_by_of(is_invalid: bool, hint_id: &str) -> Option<String> {
    if is_invalid {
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

/// The field shakes its head once each time an address is refused.
fn use_nudge_on_refusal(attempts: Signal<u32>) -> NodeRef<Div> {
    let field = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let count = attempts.get();
        let is_still = should_reduce_motion.get();
        let is_refusal = count > 0;
        if !is_refusal || is_still {
            return;
        }
        let Some(element) = field.get_untracked() else {
            return;
        };
        animate(&element, NUDGE_KEYFRAMES, NUDGE_TIMING);
    });
    field
}

/// The work email field and the button that morphs from asking to sent,
/// with the refusal under them, or the address the link went to and a way
/// to use another one.
#[component]
pub fn EmailForm(
    #[prop(into)] email: Signal<String>,
    #[prop(into)] form: Signal<FormStatus>,
    #[prop(into)] attempts: Signal<u32>,
    #[prop(into)] sent_to: Signal<String>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] on_type: Callback<String>,
    #[prop(into)] on_submit: Callback<()>,
    #[prop(into)] on_reset: Callback<()>,
) -> impl IntoView {
    let hint_id = use_id();
    let input_id = use_id();
    let is_invalid = Memo::new(move |_| form.get() == FormStatus::Invalid);
    let is_sent = Memo::new(move |_| form.get() == FormStatus::Sent);
    let is_locked = move || {
        let is_sending = form.get() == FormStatus::Sending;
        is_sending || is_sent.get()
    };
    let described_hint = hint_id.clone();
    let described_by = Signal::derive(move || described_by_of(is_invalid.get(), &described_hint));
    let invalid_value = move || is_invalid.get().to_string();
    let morph_state = Signal::derive(move || morph_state_of(form.get()));
    let button_class = Signal::derive(move || {
        let pressed = pressed_solid_of(is_pressed.get());
        cn(&["shrink-0", pressed])
    });
    let field = use_nudge_on_refusal(attempts);
    let sent_line = move || format!("We sent a sign-in link to {}", sent_to.get());
    let label_for = input_id.clone();
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_submit.run(());
    };
    view! {
        <form novalidate=true on:submit=submit class="@container flex flex-col gap-2">
            <div class="flex flex-col gap-2 @md:flex-row">
                <div node_ref=field class="min-w-0 flex-1">
                    <label for=label_for class="sr-only">
                        {SECTION.email_label}
                    </label>
                    <Input
                        id=input_id
                        attr:name="email"
                        attr:r#type="email"
                        size=ControlSize::Lg
                        attr:autocomplete="email"
                        attr:placeholder=SECTION.placeholder
                        value=email
                        attr:readonly=is_locked
                        attr:aria-invalid=invalid_value
                        aria_describedby=described_by
                        on_value_change=on_type
                    />
                </div>
                <MorphButton
                    r#type="submit"
                    size=ButtonSize::Lg
                    state=morph_state
                    labels=morph_labels()
                    idle_icon=|| view! { <ArrowRightIcon /> }
                    class=button_class
                />
            </div>
            <Fold open=is_invalid>
                <p id=hint_id class="text-destructive-ink text-xs">
                    "Enter an address like name@company.com"
                </p>
            </Fold>
            <Fold open=is_sent>
                <div class="flex items-center gap-2 pt-1 text-[13px]">
                    <Show when=move || is_sent.get()>
                        <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
                    </Show>
                    <span class="text-muted-foreground min-w-0 flex-1 truncate">{sent_line}</span>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| on_reset.run(())
                        class="shrink-0"
                    >
                        "Use another email"
                    </Button>
                </div>
            </Fold>
        </form>
    }
}
