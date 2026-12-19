use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::LoaderCircleIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::text_pattern::is_email_shaped;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::data::HERO;

const SUBMIT_DELAY_MS: u64 = 900;

const PANEL_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// The label's `layout` slide. Nothing slides under reduced motion.
const LABEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const SPINNER_KEY: &str = "spinner";

const PANEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(2.0),
    ..Target::NONE
};

const SPINNER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const PANEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: PANEL_HIDDEN,
    animate: SHOWN,
    exit: PANEL_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

const SPINNER_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SPINNER_HIDDEN,
    animate: SHOWN,
    exit: SPINNER_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: PANEL_TRANSITION,
    delay: 0.0,
    exit_transition: PANEL_TRANSITION,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Idle,
    Submitting,
    Confirmed,
}

fn email_error_of(value: &str) -> Option<&'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some("Enter your email address to join the beta");
    }
    let is_email_shaped = is_email_shaped(trimmed);
    if !is_email_shaped {
        return Some("Check the address, it should look like name@example.com");
    }
    None
}

fn submit_label_of(is_submitting: bool) -> &'static str {
    if is_submitting {
        return "Joining";
    }
    "Join the beta"
}

fn panel_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    PANEL_VARIANTS
}

fn spinner_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SPINNER_VARIANTS
}

/// The spinner as the one row of its presence while the form is busy.
fn spinner_rows_of(is_busy: bool) -> Vec<&'static str> {
    if !is_busy {
        return Vec::new();
    }
    vec![SPINNER_KEY]
}

/// What the form holds, shared by its two panels.
#[derive(Clone, Copy)]
struct WaitlistState {
    email: RwSignal<String>,
    error: RwSignal<Option<&'static str>>,
    has_tried_submit: RwSignal<bool>,
    status: RwSignal<Status>,
}

impl WaitlistState {
    fn new() -> Self {
        Self {
            email: RwSignal::new(String::new()),
            error: RwSignal::new(None),
            has_tried_submit: RwSignal::new(false),
            status: RwSignal::new(Status::Idle),
        }
    }

    /// Takes the new address, and checks it again once a send was tried.
    fn change_email(self, next_email: String) {
        let next_error = email_error_of(&next_email);
        self.email.set(next_email);
        let has_tried_submit = self.has_tried_submit.get_untracked();
        if has_tried_submit {
            self.error.set(next_error);
        }
    }

    /// Checks the address: false when it needs fixing, true when the form
    /// starts sending.
    fn submit(self) -> bool {
        let next_error = self.email.with_untracked(|email| email_error_of(email));
        self.has_tried_submit.set(true);
        self.error.set(next_error);
        if next_error.is_some() {
            return false;
        }
        self.status.set(Status::Submitting);
        true
    }

    fn start_over(self) {
        self.email.set(String::new());
        self.error.set(None);
        self.has_tried_submit.set(false);
        self.status.set(Status::Idle);
    }
}

/// The spinner of the submit button, entering and leaving its place.
#[component]
fn SpinnerRow(presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <LoaderCircleIcon class="animate-spin" />
        </span>
    }
}

/// The confirmation, entering and leaving its place. It reads the address
/// once: it stays as sent while it leaves after Use another address.
#[component]
fn ConfirmationPanel(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    form: WaitlistState,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let trimmed_email = form.email.with_untracked(|email| email.trim().to_string());
    view! {
        <div
            role="status"
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex items-start gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <StatusOrb tone=StatusOrbTone::Success />
            <div class="flex min-w-0 flex-col items-start gap-1">
                <p class="text-sm font-medium">"Check your inbox"</p>
                <p class="text-muted-foreground text-[13px]">
                    "We sent a confirmation link to "
                    <span class="text-foreground font-medium break-all">{trimmed_email}</span>
                    ". Open it to keep your place in the beta."
                </p>
                <Button
                    variant=ButtonVariant::Link
                    size=ButtonSize::Sm
                    class="h-auto px-0 py-0.5"
                    on_click=move |_| form.start_over()
                >
                    "Use another address"
                </Button>
            </div>
        </div>
    }
}

/// The form, entering and leaving its place. While it sends, and while it
/// leaves once sent, its field is read-only and its button shows the
/// spinner.
#[component]
fn FormPanel(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    form: WaitlistState,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let should_reduce_motion = use_prefers_reduced_motion();
    let spinner_motion = Signal::derive(move || spinner_variants_of(should_reduce_motion.get()));
    let input_ref = NodeRef::<html::Input>::new();
    let status = form.status;
    let error = form.error;
    let is_busy = Memo::new(move |_| status.get() != Status::Idle);
    let has_error = Memo::new(move |_| error.with(Option::is_some));
    let error_text = move || error.get().unwrap_or_default();
    let email_value = Signal::derive(move || form.email.get());
    let slide = use_layout_slide();
    let drawn_busy = RwSignal::new(is_busy.get_untracked());
    // Effects run after mount, and never on the server. The label is
    // measured before the page shows the next state, then slides there.
    Effect::new(move |_| {
        let next = is_busy.get();
        let is_drawn = drawn_busy.get_untracked() == next;
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(LABEL_TRANSITION, reduce);
        drawn_busy.set(next);
    });
    let spinner_rows = Signal::derive(move || spinner_rows_of(drawn_busy.get()));
    let spinners = use_presence_list(
        spinner_rows,
        |key: &&'static str| *key,
        PresenceMode::PopLayout,
    );
    let submit_label = move || submit_label_of(drawn_busy.get());
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_sending = form.submit();
        if is_sending {
            return;
        }
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        let _ = input.focus();
    };
    view! {
        <form
            novalidate=true
            on:submit=submit
            class="flex flex-col gap-2"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <Field invalid=has_error>
                <FieldLabel class="sr-only">"Email address"</FieldLabel>
                <div class="flex flex-col gap-2 sm:flex-row">
                    <Input
                        node_ref=input_ref
                        size=ControlSize::Lg
                        value=email_value
                        on_value_change=move |text: String| form.change_email(text)
                        attr:r#type="email"
                        attr:name="email"
                        attr:autocomplete="email"
                        attr:placeholder="you@example.com"
                        attr:readonly=move || is_busy.get()
                    />
                    <Button
                        r#type="submit"
                        size=ButtonSize::Lg
                        disabled=is_busy
                        focusable_when_disabled=true
                        class="data-disabled:opacity-100"
                    >
                        <For each=move || spinners.rows() key=|row| row.key let:row>
                            <SpinnerRow presence=row.presence motion=spinner_motion />
                        </For>
                        <span node_ref=slide.item()>{submit_label}</span>
                    </Button>
                </div>
                <Show when=move || has_error.get()>
                    <FieldError matching=ErrorMatch::Always>{error_text}</FieldError>
                </Show>
            </Field>
            <p class="text-muted-foreground text-xs">{HERO.note}</p>
        </form>
    }
    .into_any()
}

/// The form or the confirmation, as `is_confirmed` picks.
fn panel_of(
    is_confirmed: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    form: WaitlistState,
) -> AnyView {
    if is_confirmed {
        return view! { <ConfirmationPanel presence=presence motion=motion form=form /> }
            .into_any();
    }
    view! { <FormPanel presence=presence motion=motion form=form /> }.into_any()
}

/// One email field that checks the address when sent, the focus going back
/// to it to fix it. Once sent, it gives way to a confirmation that can
/// start over.
#[component]
pub fn WaitlistForm() -> impl IntoView {
    let form = WaitlistState::new();
    let status = form.status;
    let should_reduce_motion = use_prefers_reduced_motion();
    let panel_motion = Signal::derive(move || panel_variants_of(should_reduce_motion.get()));
    let is_submitting = Memo::new(move |_| status.get() == Status::Submitting);
    let is_confirmed = Signal::derive(move || status.get() == Status::Confirmed);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !is_submitting.get() {
            return;
        }
        let timeout = start_timeout(move || status.set(Status::Confirmed), SUBMIT_DELAY_MS);
        on_cleanup(move || timeout.clear());
    });
    let panels = use_swap(is_confirmed, |is_confirmed: &bool| *is_confirmed);
    view! {
        <AnimatedSize class="w-full max-w-md" content_class="relative">
            <For each=move || panels.rows() key=|row| row.key let:row>
                {panel_of(row.item, row.presence, panel_motion, form)}
            </For>
        </AnimatedSize>
    }
}
