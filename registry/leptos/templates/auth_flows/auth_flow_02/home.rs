use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{KeyIcon, LogOutIcon, PlusIcon, Trash2Icon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::data::{Passkey, Step, passkey_line_of};
use super::parts::StepTitle;
use super::session::Session;

const ROW: &str = "flex items-center gap-3 py-2.5 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0";

fn passkey_row(passkey: Passkey, session: Session) -> impl IntoView {
    let id = passkey.id;
    let remove_label = format!("Remove {}", passkey.device);
    view! {
        <li class=ROW>
            <span
                aria-hidden="true"
                class="keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg"
            >
                <KeyIcon class="size-4" />
            </span>
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{passkey.device}</p>
                <p class="text-muted-foreground text-xs">{passkey.added}</p>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label=remove_label
                on_click=move |_: ev::MouseEvent| session.remove_passkey(id)
            >
                <Trash2Icon />
            </Button>
        </li>
    }
}

#[component]
pub fn HomeStep(session: Session) -> impl IntoView {
    let passkeys = session.passkeys;
    let is_empty = Memo::new(move |_| passkeys.with(Vec::is_empty));
    let count_line = move || passkey_line_of(passkeys.with(Vec::len));
    let problem = move || {
        let problem = session.prompt_error.get()?;
        let shown = view! {
            <p
                role="alert"
                class="bg-destructive/10 text-destructive-ink rounded-lg px-3 py-2 text-[13px]"
            >
                {problem}
            </p>
        };
        Some(shown)
    };
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyState
                    title="No passkeys yet"
                    description="Add one to sign in without typing."
                />
            }
            .into_any();
        }
        view! {
            <ul aria-label="Passkeys" class="hairline-divide-y divide-border">
                <For
                    each=move || passkeys.get()
                    key=|passkey| passkey.id
                    children=move |passkey| passkey_row(passkey, session)
                />
            </ul>
        }
        .into_any()
    };
    view! {
        <span class="mx-auto">
            <Avatar seed=session.name class="size-14" />
        </span>
        <StepTitle title=session.name takes_focus=true class="items-center text-center">
            <span aria-live="polite">{count_line}</span>
        </StepTitle>
        {problem}
        {list}
        <div class="flex flex-col gap-2">
            <Button
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| session.open_prompt()
            >
                <PlusIcon />
                "Add a passkey"
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Lg
                class="w-full"
                on_click=move |_: ev::MouseEvent| session.go_to(Step::Start)
            >
                <LogOutIcon />
                "Sign out"
            </Button>
        </div>
    }
}
