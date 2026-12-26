pub mod data;
pub mod parts;
pub mod password_field;
pub mod profile_card;
pub mod rules;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, CheckIcon, FeatherIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    CREATE_MS, DONE, PRODUCT_NAME, STEP_COUNT, STEPS, TOPIC_LIMIT, TOPICS, headline_problem_of,
    position_of,
};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::profile_card::ProfileCard;
use self::rules::{email_problem_of, password_problem_of, required_problem_of};

const TOPIC: &str = "hairline-ring ring-foreground/12 bg-card text-muted-foreground hover:text-foreground aria-pressed:bg-primary/[0.08] aria-pressed:text-primary-ink aria-pressed:ring-primary/40 focus-visible:ring-ring/25 flex h-9 cursor-pointer items-center gap-1.5 rounded-full px-3.5 text-[13px] font-medium outline-none transition-[background-color,color,scale,opacity] duration-150 focus-visible:ring-[3px] active:scale-[0.97] disabled:pointer-events-none disabled:opacity-50 motion-reduce:active:scale-100";

fn key_of(step: usize) -> &'static str {
    let info = STEPS.get(step);
    let Some(info) = info else {
        return "done";
    };
    info.key
}

fn fill_of(index: usize, step: usize) -> &'static str {
    if index <= step {
        return "bg-primary block h-1 origin-left rounded-full transition-[scale] duration-200 ease-(--ease-out-strong)";
    }
    "bg-primary block h-1 origin-left scale-x-0 rounded-full transition-[scale] duration-200 ease-(--ease-out-strong)"
}

#[component]
fn Progress(step: RwSignal<usize>) -> impl IntoView {
    let position = move || position_of(step.get() + 1);
    let line = move || {
        let info = STEPS.get(step.get());
        let name = info.map_or("Done", |info| info.name);
        format!("Step {} of {STEP_COUNT}, {name}", position())
    };
    let bars = (0..STEP_COUNT).map(|index| {
        view! {
            <span class="bg-foreground/[0.08] block overflow-hidden rounded-full">
                <span class=move || fill_of(index, step.get())></span>
            </span>
        }
    });
    view! {
        <div class="flex flex-col gap-2">
            <div
                role="progressbar"
                aria-label="Sign-up progress"
                aria-valuemin="1"
                aria-valuemax=STEP_COUNT.to_string()
                aria-valuenow=move || position().to_string()
                aria-valuetext=line
                class="grid grid-cols-4 gap-1.5"
            >
                {bars.collect_view()}
            </div>
            <p class="text-muted-foreground text-xs tabular-nums">{line}</p>
        </div>
    }
}

#[component]
fn ReviewRow(
    label: &'static str,
    #[prop(into)] value: String,
    #[prop(into)] on_edit: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="flex items-center gap-3 py-2.5">
            <div class="min-w-0 flex-1">
                <dt class="text-muted-foreground text-xs">{label}</dt>
                <dd class="truncate text-[13px] font-medium">{value}</dd>
            </div>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:aria-label=format!("Edit {label}")
                on_click=move |_: ev::MouseEvent| on_edit.run(())
            >
                "Edit"
            </Button>
        </div>
    }
}

fn topic_view(topic: &'static str, topics: RwSignal<Vec<&'static str>>) -> impl IntoView {
    let is_chosen = Memo::new(move |_| topics.with(|chosen| chosen.contains(&topic)));
    let is_blocked = move || {
        let is_full = topics.with(Vec::len) == TOPIC_LIMIT;
        is_full && !is_chosen.get()
    };
    let toggle = move |_: ev::MouseEvent| {
        if is_chosen.get_untracked() {
            topics.update(|list| list.retain(|chosen| *chosen != topic));
            return;
        }
        topics.update(|list| list.push(topic));
    };
    let check = move || {
        is_chosen
            .get()
            .then(|| view! { <CheckIcon class="size-3.5" /> })
    };
    view! {
        <button
            type="button"
            aria-pressed=move || is_chosen.get().to_string()
            disabled=is_blocked
            on:click=toggle
            class=TOPIC
        >
            {check}
            {topic}
        </button>
    }
}

fn trimmed(text: RwSignal<String>) -> String {
    text.with_untracked(|text| text.trim().to_string())
}

#[component]
pub fn Auth09() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let has_moved = RwSignal::new(false);
    let is_creating = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let headline = RwSignal::new(String::new());
    let headline_error = RwSignal::new(None::<String>);
    let topics = RwSignal::new(Vec::<&'static str>::new());

    use_delay(is_creating, CREATE_MS, move || {
        is_creating.set(false);
        step.set(DONE);
    });

    let go_to = move |next: usize| {
        has_moved.set(true);
        step.set(next);
    };

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_creating.get_untracked() {
            return;
        }
        let current = step.get_untracked();
        let has_problem = match current {
            0 => {
                let email_problem = email.with_untracked(|text| email_problem_of(text));
                let password_problem = password.with_untracked(|text| password_problem_of(text));
                let has_email_problem = email_problem.is_some();
                let has_password_problem = password_problem.is_some();
                email_error.set(email_problem);
                password_error.set(password_problem);
                has_email_problem || has_password_problem
            }
            1 => {
                let name_problem =
                    name.with_untracked(|text| required_problem_of(text, "Enter your name"));
                let headline_problem = headline.with_untracked(|text| headline_problem_of(text));
                let has_name_problem = name_problem.is_some();
                let has_headline_problem = headline_problem.is_some();
                name_error.set(name_problem);
                headline_error.set(headline_problem);
                has_name_problem || has_headline_problem
            }
            _ => false,
        };
        if has_problem {
            focus_problem();
            return;
        }
        let is_last = current + 1 == STEP_COUNT;
        if is_last {
            is_creating.set(true);
            return;
        }
        go_to(current + 1);
    };

    let start_again = move |_: ev::MouseEvent| {
        email.set(String::new());
        password.set(String::new());
        name.set(String::new());
        headline.set(String::new());
        topics.set(Vec::new());
        step.set(0);
    };

    let account_fields = move || {
        view! {
            <TextField
                label="Email"
                kind="email"
                autocomplete="email"
                placeholder="name@company.com"
                value=email
                error=email_error
            />
            <PasswordField
                label="Choose a password"
                autocomplete="new-password"
                value=password
                error=password_error
            />
            <RuleList password=password />
        }
    };

    let profile_fields = move || {
        view! {
            <TextField
                label="Your name"
                autocomplete="name"
                placeholder="Oriane Veldt"
                value=name
                error=name_error
            />
            <TextField
                label="One line about you"
                placeholder="Makes boxes out of old maps"
                hint="Optional, up to 60 characters."
                value=headline
                error=headline_error
            />
        }
    };

    let topic_fields = move || {
        let count_line = move || {
            let count = topics.with(Vec::len);
            format!("{count} of {TOPIC_LIMIT} picked")
        };
        let chips = TOPICS.map(|topic| topic_view(topic, topics));
        view! {
            <div role="group" aria-label="Topics" class="flex flex-wrap gap-2">
                {chips.collect_view()}
            </div>
            <p aria-live="polite" class="text-muted-foreground text-xs tabular-nums">
                {count_line}
            </p>
        }
    };

    let review_fields = move || {
        let topic_line = topics.with_untracked(|chosen| chosen.join(", "));
        let shown_topics = match topic_line.is_empty() {
            true => "None picked".to_string(),
            false => topic_line,
        };
        let headline_line = trimmed(headline);
        let shown_headline = match headline_line.is_empty() {
            true => "Left empty".to_string(),
            false => headline_line,
        };
        view! {
            <dl class="hairline-divide-y divide-border bg-card hairline-ring ring-border rounded-xl px-4 py-1">
                <ReviewRow label="Email" value=trimmed(email) on_edit=move |_: ()| go_to(0) />
                <ReviewRow label="Name" value=trimmed(name) on_edit=move |_: ()| go_to(1) />
                <ReviewRow label="One line" value=shown_headline on_edit=move |_: ()| go_to(1) />
                <ReviewRow label="Topics" value=shown_topics on_edit=move |_: ()| go_to(2) />
            </dl>
        }
    };

    let done_step = move || {
        let person = trimmed(name);
        view! {
            <StatusOrb tone=StatusOrbTone::Success />
            <StepTitle title=format!("Welcome, {person}") takes_focus=true>
                "Your profile is live. Confirm your email within a week to keep posting."
            </StepTitle>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=start_again
            >
                "Create another account"
            </Button>
        }
    };

    let shown_step = move || {
        let current = step.get();
        let Some(info) = STEPS.get(current) else {
            return done_step().into_any();
        };
        let takes_focus = has_moved.get_untracked();
        let fields = match current {
            0 => account_fields().into_any(),
            1 => profile_fields().into_any(),
            2 => topic_fields().into_any(),
            _ => review_fields().into_any(),
        };
        let is_last = current + 1 == STEP_COUNT;
        let submit_label = match is_last {
            true => "Create account",
            false => "Continue",
        };
        let has_back = current > 0;
        let back = has_back.then(|| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    disabled=is_creating
                    on_click=move |_: ev::MouseEvent| go_to(current - 1)
                >
                    <ArrowLeftIcon />
                    "Back"
                </Button>
            }
        });
        view! {
            <StepTitle title=info.title takes_focus=takes_focus>
                {info.line}
            </StepTitle>
            <form novalidate=true on:submit=submit class="flex flex-col gap-5">
                {fields}
                <div class="flex gap-2">
                    {back}
                    <SubmitButton
                        label=submit_label
                        working_label="Creating account"
                        is_working=is_creating
                        class="min-w-0 flex-1"
                    />
                </div>
            </form>
        }
        .into_any()
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <div
            data-auth-page="true"
            class="bg-background text-foreground grid min-h-dvh w-full lg:grid-cols-[minmax(0,1fr)_26rem]"
        >
            <main class="flex min-w-0 flex-col gap-10 px-5 py-6 sm:px-10">
                <BrandLine name=PRODUCT_NAME>
                    <FeatherIcon class="size-4" />
                </BrandLine>
                <div class="mx-auto flex w-full max-w-md flex-1 flex-col justify-center gap-8">
                    <Progress step=step />
                    <AnimatedSize content_class="relative">
                        <StepSwap step_key=step_key>{shown_step}</StepSwap>
                    </AnimatedSize>
                </div>
            </main>
            <aside
                aria-label="Your profile card"
                class="bg-sidebar flex flex-col items-center justify-center gap-4 px-5 py-10"
            >
                <ProfileCard name=name headline=headline topics=topics />
                <p class="text-muted-foreground text-xs">"How members will see you"</p>
            </aside>
        </div>
    }
}
