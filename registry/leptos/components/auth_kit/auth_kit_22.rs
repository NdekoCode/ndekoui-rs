use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{EyeIcon, EyeOffIcon, FingerprintIcon, KeyIcon, ShieldCheckIcon};

use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthDivider, SubmitButton, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

const WORK_MS: u64 = 900;

const TRUST_SECONDS: u32 = 120;

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const ACCESS_KEY: &str = "hld_key_7Qm2Xv9Rt4Wb8Nz3";

const HIDDEN_KEY: &str = "hld_key_················";

const PANEL: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-xl overflow-hidden rounded-xl text-[13px]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Proof {
    Password,
    Passkey,
}

fn proof_problem_of(proof: Proof, password: &str) -> Option<String> {
    if proof == Proof::Passkey {
        return None;
    }
    if password == PREVIEW_PASSWORD {
        return None;
    }
    Some("That password is not right".to_string())
}

fn shown_key_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return ACCESS_KEY;
    }
    HIDDEN_KEY
}

fn action_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide";
    }
    "Reveal"
}

fn action_glyph_of(is_revealed: bool) -> AnyView {
    if is_revealed {
        return view! { <EyeOffIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

#[component]
pub fn AuthKit22() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let wants_key = RwSignal::new(false);
    let proof = RwSignal::new(None::<Proof>);
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let seconds = use_countdown();

    let check = move || {
        let Some(given) = proof.get_untracked() else {
            return;
        };
        proof.set(None);
        let problem = password.with_untracked(|password| proof_problem_of(given, password));
        let is_confirmed = problem.is_none();
        error.set(problem);
        if is_confirmed {
            seconds.set(TRUST_SECONDS);
            wants_key.set(true);
            is_open.set(false);
        }
    };
    use_after(move || proof.get().is_some(), WORK_MS, check);

    let toggle_key = move |_: ev::MouseEvent| {
        let is_trusted = seconds.get_untracked() > 0;
        if is_trusted {
            wants_key.update(|current| *current = !*current);
            return;
        }
        password.set(String::new());
        error.set(None);
        is_open.set(true);
    };
    let change_open = move |next: bool| {
        if !next {
            proof.set(None);
        }
        is_open.set(next);
    };
    let change_password = move |text: String| {
        password.set(text);
        error.set(None);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if password.with_untracked(String::is_empty) {
            error.set(Some("Enter your password".to_string()));
            return;
        }
        proof.set(Some(Proof::Password));
    };
    let use_passkey = move |_: ()| proof.set(Some(Proof::Passkey));

    let is_trusted = Memo::new(move |_| seconds.get() > 0);
    let is_revealed = Memo::new(move |_| {
        let is_trusted = is_trusted.get();
        let wants_key = wants_key.get();
        is_trusted && wants_key
    });
    let is_checking = Memo::new(move |_| proof.get().is_some());
    let glyph_key = Signal::derive(move || is_revealed.get().to_string());
    view! {
        <section class=PANEL>
            <header class="border-border flex flex-col gap-0.5 border-b px-4 py-3 sm:px-5">
                <h2 class="text-sm font-semibold">"Access key"</h2>
                <p class="text-muted-foreground text-pretty">
                    "Anyone who has it can read your workspace."
                </p>
            </header>
            <div class="flex flex-wrap items-center gap-3 px-4 py-4 sm:px-5">
                <KeyIcon class="text-muted-foreground size-4 shrink-0" />
                <code class="min-w-0 flex-1 basis-48 font-mono text-xs break-all">
                    {move || shown_key_of(is_revealed.get())}
                </code>
                <Show when=move || is_revealed.get()>
                    <CopyButton text=ACCESS_KEY label="Copy the access key" />
                </Show>
                <Button r#type="button" variant=ButtonVariant::Outline on_click=toggle_key>
                    <Swap swap_key=glyph_key>{move || action_glyph_of(is_revealed.get())}</Swap>
                    {move || action_label_of(is_revealed.get())}
                </Button>
            </div>
            <Fold open=is_trusted>
                <p class="bg-foreground/[0.025] text-muted-foreground flex items-center gap-2 px-4 py-3 text-xs sm:px-5">
                    <ShieldCheckIcon class="text-success-foreground size-4 shrink-0" />
                    <span>
                        "You confirmed it is you. We ask again in "
                        <span class="text-foreground tabular-nums">
                            {move || clock_of(seconds.get())}
                        </span>
                    </span>
                </p>
            </Fold>
            <Dialog open=is_open on_open_change=change_open>
                <DialogContent class="max-w-sm">
                    <DialogHeader>
                        <DialogTitle>"Confirm it is you"</DialogTitle>
                        <DialogDescription>
                            "The access key opens your workspace, so we check before showing it."
                        </DialogDescription>
                    </DialogHeader>
                    <div class="flex flex-col gap-4">
                        <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                            <PasswordField
                                label="Password"
                                value=password
                                error=error
                                autocomplete="current-password"
                                read_only=is_checking
                                on_value_change=change_password
                            />
                            <SubmitButton
                                label="Confirm and reveal"
                                working_label="Checking"
                                is_working=is_checking
                            />
                        </form>
                        <AuthDivider label="or" />
                        <StepAction disabled=is_checking on_action=use_passkey>
                            <FingerprintIcon />
                            "Use a passkey"
                        </StepAction>
                        <PreviewNote
                            text="The password this preview accepts is"
                            secret=PREVIEW_PASSWORD
                        />
                    </div>
                </DialogContent>
            </Dialog>
        </section>
    }
}
