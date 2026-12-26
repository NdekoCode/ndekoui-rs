use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, EyeIcon, EyeOffIcon};
use ndekoui_leptos::use_id;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{AuthCard, AuthHead, ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SAVE_MS: u64 = 1200;

const CURRENT_PASSWORD: &str = "harbour-lamp-42";

const MIN_LENGTH: usize = 12;

const RULE: &str = "flex items-center gap-2 text-xs transition-colors duration-150";

const RULE_MARK: &str = "flex size-4 shrink-0 items-center justify-center rounded-full transition-colors duration-150 [&>svg]:size-3";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Saving,
    Saved,
}

type Rule = (&'static str, bool);

fn rules_of(next: &str, current: &str) -> [Rule; 3] {
    let is_long = next.chars().count() >= MIN_LENGTH;
    let has_letter = next.chars().any(char::is_alphabetic);
    let has_other = next.chars().any(|character| !character.is_alphabetic());
    let is_mixed = has_letter && has_other;
    let is_new = !next.is_empty() && next != current;
    [
        ("12 characters or more", is_long),
        ("Letters with a number or a symbol", is_mixed),
        ("Different from the current one", is_new),
    ]
}

fn passes_all(rules: [Rule; 3]) -> bool {
    rules.iter().all(|(_, is_met)| *is_met)
}

fn current_problem_of(current: &str) -> Option<String> {
    if current.is_empty() {
        return Some("Enter your current password".to_string());
    }
    if current != CURRENT_PASSWORD {
        return Some("This is not your current password".to_string());
    }
    None
}

fn rule_tone_of(is_met: bool) -> &'static str {
    if is_met {
        return "text-foreground";
    }
    "text-muted-foreground"
}

fn mark_tone_of(is_met: bool) -> &'static str {
    if is_met {
        return "bg-success/15 text-success-foreground";
    }
    "bg-foreground/[0.06] text-transparent"
}

fn input_type_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide password";
    }
    "Show password"
}

fn saved_line_of(signs_out: bool) -> &'static str {
    if signs_out {
        return "Your 3 other devices are signed out. This one stays open.";
    }
    "Your other devices stay signed in."
}

fn step_key_of(phase: Phase) -> &'static str {
    if phase == Phase::Saved {
        return "saved";
    }
    "form"
}

#[component]
fn PasswordInput(
    #[prop(into)] value: Signal<String>,
    autocomplete: &'static str,
    #[prop(into)] on_value_change: Callback<String>,
) -> impl IntoView {
    let is_shown = RwSignal::new(false);
    let toggle = move |_: ev::MouseEvent| is_shown.update(|is_open| *is_open = !*is_open);
    view! {
        <div class="relative">
            <Input
                attr:r#type=move || input_type_of(is_shown.get())
                attr:autocomplete=autocomplete
                value=value
                on_value_change=on_value_change
                class="pe-9"
            />
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground absolute inset-y-0 end-0.5 my-auto"
                attr:aria-label=move || reveal_label_of(is_shown.get())
                on_click=toggle
            >
                <Show
                    when=move || is_shown.get()
                    fallback=|| view! { <EyeIcon class="size-4" /> }
                >
                    <EyeOffIcon class="size-4" />
                </Show>
            </Button>
        </div>
    }
}

#[component]
pub fn AuthKit34() -> impl IntoView {
    let current = RwSignal::new(String::new());
    let current_error = RwSignal::new(None::<String>);
    let next = RwSignal::new(String::new());
    let signs_out = RwSignal::new(true);
    let phase = RwSignal::new(Phase::Editing);
    let timeouts = use_timeouts();
    let checkbox_id = StoredValue::new(use_id());
    let rules = Memo::new(move |_| {
        let typed = current.get();
        next.with(|next| rules_of(next, &typed))
    });
    let is_weak = Signal::derive(move || !passes_all(rules.get()));
    let has_error = Signal::derive(move || current_error.with(Option::is_some));
    let is_saving = Signal::derive(move || phase.get() == Phase::Saving);
    let step_key = Signal::derive(move || step_key_of(phase.get()));
    let shown_key = Memo::new(move |_| step_key_of(phase.get()));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = current.with_untracked(|current| current_problem_of(current));
        let has_problem = problem.is_some();
        current_error.set(problem);
        let is_editing = phase.get_untracked() == Phase::Editing;
        let can_save = !has_problem && !is_weak.get_untracked() && is_editing;
        if can_save {
            phase.set(Phase::Saving);
            timeouts.schedule(move || phase.set(Phase::Saved), SAVE_MS);
        }
    };
    let restart = move |_: ev::MouseEvent| {
        current.set(String::new());
        next.set(String::new());
        phase.set(Phase::Editing);
    };
    let change_current = move |value: String| {
        current.set(value);
        current_error.set(None);
    };
    let change_next = move |value: String| next.set(value);
    let change_signs_out = move |is_on: bool| signs_out.set(is_on);
    let rule_rows = move || {
        let rows = rules.get().into_iter().map(|(label, is_met)| {
            view! {
                <li class=cn(&[RULE, rule_tone_of(is_met)])>
                    <span class=cn(&[RULE_MARK, mark_tone_of(is_met)])>
                        <CheckIcon />
                    </span>
                    {label}
                    {is_met.then(|| view! { <span class="sr-only">"done"</span> })}
                </li>
            }
        });
        rows.collect_view()
    };
    let saved_step = move || {
        view! {
            <DrawnCheck tone=DrawnCheckTone::Success class="self-center" />
            <div role="status" class="flex flex-col gap-1.5 text-center">
                <h2 class="text-lg font-semibold text-balance">"Password changed"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    {move || saved_line_of(signs_out.get())}
                </p>
            </div>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=restart>
                "Change it again"
            </Button>
        }
        .into_any()
    };
    let form_step = move || {
        view! {
            <AuthHead title="Change your password">
                "For this demo the current one is "
                <span class="text-foreground font-medium">{CURRENT_PASSWORD}</span>
            </AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-5">
                <Field invalid=has_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Current password"</FieldLabel>
                    <PasswordInput
                        value=current
                        autocomplete="current-password"
                        on_value_change=change_current
                    />
                    <ErrorPresence error=current_error />
                </Field>
                <Field class="gap-1.5">
                    <FieldLabel>"New password"</FieldLabel>
                    <PasswordInput
                        value=next
                        autocomplete="new-password"
                        on_value_change=change_next
                    />
                    <ul class="flex flex-col gap-1.5 pt-1.5">{rule_rows}</ul>
                </Field>
                <label
                    for=checkbox_id.get_value()
                    class="bg-foreground/[0.03] flex cursor-pointer items-start gap-3 rounded-lg p-3 text-[13px]"
                >
                    <Checkbox
                        id=checkbox_id.get_value()
                        checked=signs_out
                        on_checked_change=change_signs_out
                    />
                    <span class="flex flex-col gap-0.5">
                        <span class="font-medium">"Sign out my 3 other devices"</span>
                        <span class="text-muted-foreground text-xs text-pretty">
                            "Best if you think someone knows your password"
                        </span>
                    </span>
                </label>
                <SubmitButton
                    label="Change password"
                    working_label="Changing"
                    is_working=is_saving
                    disabled=is_weak
                />
            </form>
        }
        .into_any()
    };
    let step = move || match shown_key.get() {
        "saved" => saved_step(),
        _ => form_step(),
    };

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{step}</StepSwap>
        </AuthCard>
    }
}
