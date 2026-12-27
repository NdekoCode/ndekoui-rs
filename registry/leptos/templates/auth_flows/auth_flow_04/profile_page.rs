use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::console::Console;
use super::data::{Profile, WORK_MS};
use super::panel::Panel;
use super::parts::{TextField, focus_problem, use_delay};
use super::rules::{email_problem_of, required_problem_of};

#[component]
pub fn ProfilePage(console: Console) -> impl IntoView {
    let saved = console.profile.get_untracked();
    let name = RwSignal::new(saved.name);
    let email = RwSignal::new(saved.email);
    let title = RwSignal::new(saved.title);
    let name_error = RwSignal::new(None::<String>);
    let email_error = RwSignal::new(None::<String>);
    let title_error = RwSignal::new(None::<String>);
    let is_saving = RwSignal::new(false);

    let draft = Memo::new(move |_| Profile {
        name: name.get().trim().to_string(),
        email: email.get().trim().to_string(),
        title: title.get().trim().to_string(),
    });
    let draft_name = Signal::derive(move || draft.get().name);
    let is_changed = Memo::new(move |_| draft.get() != console.profile.get());
    let is_same = Signal::derive(move || !is_changed.get());
    let cannot_discard = Signal::derive(move || is_same.get() || is_saving.get());

    use_delay(is_saving, WORK_MS, move || {
        is_saving.set(false);
        let profile = draft.get_untracked();
        console.save_profile(profile);
        toast::success("Profile saved", ToastOptions::new());
    });

    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_busy = is_saving.get_untracked();
        let has_nothing = is_same.get_untracked();
        if is_busy || has_nothing {
            return;
        }
        let name_problem = name.with_untracked(|name| required_problem_of(name, "Enter your name"));
        let email_problem = email.with_untracked(|email| email_problem_of(email));
        let has_problem = name_problem.is_some() || email_problem.is_some();
        name_error.set(name_problem);
        email_error.set(email_problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_saving.set(true);
    };

    let discard = move |_: ev::MouseEvent| {
        let saved = console.profile.get_untracked();
        name.set(saved.name);
        email.set(saved.email);
        title.set(saved.title);
        name_error.set(None);
        email_error.set(None);
        title_error.set(None);
    };

    view! {
        <Panel>
            <form novalidate=true on:submit=save class="flex flex-col gap-5">
                <div class="flex items-center gap-4">
                    <Avatar seed=draft_name class="size-14" />
                    <p class="text-muted-foreground text-[13px] text-pretty">
                        "Your picture is drawn from your name."
                    </p>
                </div>
                <div class="grid gap-4 sm:grid-cols-2">
                    <TextField
                        label="Name"
                        autocomplete="name"
                        value=name
                        error=name_error
                        read_only=is_saving
                    />
                    <TextField
                        label="Job title"
                        autocomplete="organization-title"
                        value=title
                        error=title_error
                        read_only=is_saving
                    />
                </div>
                <TextField
                    label="Email"
                    kind="email"
                    autocomplete="email"
                    hint="You sign in with this address."
                    value=email
                    error=email_error
                    read_only=is_saving
                />
                <div class="flex flex-wrap justify-end gap-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Lg
                        disabled=cannot_discard
                        focusable_when_disabled=true
                        on_click=discard
                    >
                        "Discard"
                    </Button>
                    <SubmitButton
                        label="Save changes"
                        working_label="Saving"
                        is_working=is_saving
                        disabled=is_same
                        class="w-auto"
                    />
                </div>
            </form>
        </Panel>
    }
}
