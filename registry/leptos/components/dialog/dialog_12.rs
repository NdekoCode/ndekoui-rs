use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

/// Where the code stands.
#[derive(Clone, Copy, PartialEq)]
enum CodeStatus {
    Entry,
    Invalid,
    Verified,
}

/// What the dialog shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    Entry,
    Verified,
}

const CORRECT_CODE: &str = "6548";

const CODE_LENGTH: usize = 4;

const LATER_POSITIONS: [usize; 3] = [2, 3, 4];

const BRAND_STYLE: &str = "--gem:var(--primary)";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const MARK_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const MARK_VARIANTS: PresenceMotion = PresenceMotion {
    initial: MARK_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: MARK_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const CONTENT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const CONTENT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: CONTENT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: CONTENT_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn mark_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    MARK_VARIANTS
}

fn content_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CONTENT_VARIANTS
}

fn step_of(status: CodeStatus) -> Step {
    if status == CodeStatus::Verified {
        return Step::Verified;
    }
    Step::Entry
}

fn title_of(step: Step) -> &'static str {
    match step {
        Step::Entry => "Enter the confirmation code",
        Step::Verified => "Email confirmed",
    }
}

fn description_of(step: Step) -> String {
    match step {
        Step::Entry => format!(
            "We sent a 4-digit code to amara@example.com. For this preview, use {CORRECT_CODE}."
        ),
        Step::Verified => "Your address is verified. You can close this window.".to_string(),
    }
}

fn digit_label_of(position: usize) -> String {
    format!("Digit {position} of {CODE_LENGTH}")
}

fn focus_by_id(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let Ok(element) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = element.focus();
}

/// What the code entry and the close button read.
#[derive(Clone, Copy)]
struct CodeEntry {
    code: RwSignal<String>,
    status: RwSignal<CodeStatus>,
    otp_id: StoredValue<String>,
    close_id: StoredValue<String>,
    content_variants: Signal<PresenceMotion>,
}

#[component]
fn AcmeMark() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            style=BRAND_STYLE
            class="gem-plate flex size-10 shrink-0 items-center justify-center rounded-xl"
        >
            <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2.25"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="size-5"
            >
                <path d="M12 4.5 20 19H4l8-14.5Z" />
                <path d="M8.75 14h6.5" />
            </svg>
        </span>
    }
}

/// The mark of a step: the brand while the code is due, a success orb
/// once it is confirmed.
#[component]
fn MarkSwap(step: Step, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let mark = move || {
        if step == Step::Verified {
            return view! { <StatusOrb tone=StatusOrbTone::Success /> }.into_any();
        }
        view! { <AcmeMark /> }.into_any()
    };
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {mark}
        </span>
    }
}

/// The title of a step, entering and leaving its place.
#[component]
fn TitleSwap(step: Step, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="block" style=move || presence.style() node_ref=presence.node()>
            {title_of(step)}
        </span>
    }
}

/// The description of a step, entering and leaving its place.
#[component]
fn DescriptionSwap(
    step: Step,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="block" style=move || presence.style() node_ref=presence.node()>
            {description_of(step)}
        </span>
    }
}

/// The body of a step: the code entry, or the close button once confirmed.
#[component]
fn BodySwap(step: Step, presence: PresenceRow, entry: CodeEntry) -> impl IntoView {
    let presence = use_row_presence(presence, entry.content_variants);
    if step == Step::Verified {
        let close_class = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        return view! {
            <div class="flex justify-center" style=move || presence.style() node_ref=presence.node()>
                <DialogClose class=close_class attr:id=entry.close_id.get_value()>
                    "Close"
                </DialogClose>
            </div>
        }
        .into_any();
    }
    view! {
        <div
            class="flex flex-col items-center gap-3"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <CodeFields entry=entry />
        </div>
    }
    .into_any()
}

/// The code's label, its four slots, the error, and the resend link.
#[component]
fn CodeFields(entry: CodeEntry) -> impl IntoView {
    let CodeEntry {
        code,
        status,
        otp_id,
        ..
    } = entry;
    let is_invalid = Signal::derive(move || status.get() == CodeStatus::Invalid);
    let invalid = move || is_invalid.get().to_string();
    let error = use_presence(is_invalid, FADE_VARIANTS);
    let update_code = move |next_code: String| {
        let is_retyping = !next_code.is_empty();
        code.set(next_code);
        let was_invalid = status.get_untracked() == CodeStatus::Invalid;
        if was_invalid && is_retyping {
            status.set(CodeStatus::Entry);
        }
    };
    let verify_code = move |complete_code: String| {
        if complete_code == CORRECT_CODE {
            status.set(CodeStatus::Verified);
            return;
        }
        status.set(CodeStatus::Invalid);
        code.set(String::new());
        otp_id.with_value(|id| focus_by_id(id));
    };
    let later_inputs = move || {
        let inputs = LATER_POSITIONS.into_iter().map(|position| {
            view! {
                <OtpFieldInput aria_label=digit_label_of(position) attr:aria-invalid=invalid />
            }
        });
        inputs.collect_view()
    };
    view! {
        <label for=otp_id.get_value() class="sr-only">
            "Confirmation code"
        </label>
        <OtpField
            id=otp_id.get_value()
            length=CODE_LENGTH
            value=code
            on_value_change=update_code
            on_value_complete=verify_code
        >
            <OtpFieldInput attr:aria-invalid=invalid />
            {later_inputs}
        </OtpField>
        <Show when=move || error.is_mounted()>
            <p
                role="alert"
                class="text-destructive-ink text-center text-xs"
                style=move || error.style()
                node_ref=error.node()
            >
                "That code does not match. Check the email and try again."
            </p>
        </Show>
        <Button r#type="button" variant=ButtonVariant::Link size=ButtonSize::Sm>
            "Resend code"
        </Button>
    }
}

/// A code check in a dialog: four slots, an error on a wrong code, and a
/// success orb with a close button once the code matches.
#[component]
pub fn Dialog12() -> impl IntoView {
    let otp_id = use_id();
    let close_id = format!("{otp_id}-close");
    let code = RwSignal::new(String::new());
    let status = RwSignal::new(CodeStatus::Entry);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark_variants = Signal::derive(move || mark_variants_of(should_reduce_motion.get()));
    let content_variants = Signal::derive(move || content_variants_of(should_reduce_motion.get()));
    let step = Signal::derive(move || step_of(status.get()));
    let is_verified = Memo::new(move |_| status.get() == CodeStatus::Verified);
    let mark_swap = use_swap(step, |step: &Step| *step);
    let title_swap = use_swap(step, |step: &Step| *step);
    let description_swap = use_swap(step, |step: &Step| *step);
    let body_swap = use_swap(step, |step: &Step| *step);
    let entry = CodeEntry {
        code,
        status,
        otp_id: StoredValue::new(otp_id),
        close_id: StoredValue::new(close_id),
        content_variants,
    };
    Effect::new(move |_| {
        if !is_verified.get() {
            return;
        }
        entry.close_id.with_value(|id| focus_by_id(id));
    });
    let reset_on_open = move |open: bool| {
        if !open {
            return;
        }
        code.set(String::new());
        status.set(CodeStatus::Entry);
    };
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    view! {
        <Dialog on_open_change=reset_on_open>
            <DialogTrigger class=trigger_class>"Confirm email"</DialogTrigger>
            <DialogContent class="max-w-md" content_class="relative gap-5">
                <div class="flex flex-col items-center gap-4">
                    <span class="relative flex size-10 items-center justify-center">
                        <For each=move || mark_swap.rows() key=|row| row.key let:row>
                            <MarkSwap step=row.item presence=row.presence motion=mark_variants />
                        </For>
                    </span>
                    <DialogHeader class="px-8 text-center">
                        <DialogTitle class="relative">
                            <For each=move || title_swap.rows() key=|row| row.key let:row>
                                <TitleSwap
                                    step=row.item
                                    presence=row.presence
                                    motion=content_variants
                                />
                            </For>
                        </DialogTitle>
                        <DialogDescription class="relative">
                            <For each=move || description_swap.rows() key=|row| row.key let:row>
                                <DescriptionSwap
                                    step=row.item
                                    presence=row.presence
                                    motion=content_variants
                                />
                            </For>
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <For each=move || body_swap.rows() key=|row| row.key let:row>
                    <BodySwap step=row.item presence=row.presence entry=entry />
                </For>
            </DialogContent>
        </Dialog>
    }
}
