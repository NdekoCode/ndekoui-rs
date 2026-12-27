use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArchiveIcon, LogOutIcon, PlusIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::data::{CHORES, PRODUCT_NAME, Step, first_name_of};
use super::parts::{BrandLine, StepTitle, focus_title};
use super::session::Session;

const DONE_TEXT: &str = "text-muted-foreground min-w-0 flex-1 truncate text-[13px] line-through transition-colors duration-150";

const OPEN_TEXT: &str =
    "text-foreground min-w-0 flex-1 truncate text-[13px] transition-colors duration-150";

#[derive(Clone, PartialEq, Eq)]
struct Chore {
    id: usize,
    label: String,
    owner: String,
    is_done: bool,
}

fn first_chores() -> Vec<Chore> {
    let chores = CHORES.iter().enumerate().map(|(id, (label, owner))| Chore {
        id,
        label: label.to_string(),
        owner: owner.to_string(),
        is_done: false,
    });
    chores.collect()
}

fn text_class_of(is_done: bool) -> &'static str {
    if is_done {
        return DONE_TEXT;
    }
    OPEN_TEXT
}

fn left_line_of(chores: &[Chore]) -> String {
    let left = chores.iter().filter(|chore| !chore.is_done).count();
    match left {
        0 => "Everything is done.".to_string(),
        1 => "1 thing left for the house.".to_string(),
        _ => format!("{left} things left for the house."),
    }
}

fn chore_row(chore: Chore, chores: RwSignal<Vec<Chore>>) -> impl IntoView {
    let id = chore.id;
    let is_done = Memo::new(move |_| {
        chores.with(|list| list.iter().any(|chore| chore.id == id && chore.is_done))
    });
    let toggle = move |_: bool| {
        chores.update(|list| {
            let found = list.iter_mut().find(|chore| chore.id == id);
            if let Some(chore) = found {
                chore.is_done = !chore.is_done;
            }
        });
    };
    view! {
        <li>
            <label class="hover:bg-foreground/[0.03] flex cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2.5 transition-colors duration-150">
                <Checkbox checked=is_done on_checked_change=toggle />
                <span class=move || text_class_of(is_done.get())>{chore.label}</span>
                <span class="text-muted-foreground shrink-0 text-xs">{chore.owner}</span>
            </label>
        </li>
    }
}

#[component]
pub fn HomeScreen(session: Session) -> impl IntoView {
    let chores = RwSignal::new(first_chores());
    let next_id = RwSignal::new(CHORES.len());
    let draft = RwSignal::new(String::new());

    let title = Signal::derive(move || {
        let first_name = session.name.with(|name| first_name_of(name));
        format!("Good evening, {first_name}")
    });
    let left_line = move || chores.with(|list| left_line_of(list));
    let has_done = Memo::new(move |_| chores.with(|list| list.iter().any(|chore| chore.is_done)));
    let is_empty = Memo::new(move |_| chores.with(Vec::is_empty));
    let is_draft_empty = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));

    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let label = draft.with_untracked(|draft| draft.trim().to_string());
        if label.is_empty() {
            return;
        }
        let id = next_id.get_untracked();
        let chore = Chore {
            id,
            label,
            owner: "You".to_string(),
            is_done: false,
        };
        chores.update(|list| list.push(chore));
        next_id.set(id + 1);
        draft.set(String::new());
    };

    let empty_view = move || {
        is_empty.get().then(|| {
            view! {
                <EmptyState
                    title="Nothing on the list"
                    description="Add the first thing the house needs."
                />
            }
        })
    };
    let clear_done = move |_: ev::MouseEvent| {
        chores.update(|list| list.retain(|chore| !chore.is_done));
        focus_title();
    };
    let clear_view = move || {
        has_done.get().then(|| {
            view! {
                <Button variant=ButtonVariant::Outline class="w-fit" on_click=clear_done>
                    "Clear finished"
                </Button>
            }
        })
    };

    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-10 px-4 py-6 sm:px-8"
        >
            <header class="mx-auto flex w-full max-w-2xl items-center justify-between gap-4">
                <BrandLine name=PRODUCT_NAME>
                    <ArchiveIcon class="size-4" />
                </BrandLine>
                <div class="flex items-center gap-2">
                    <Avatar seed=session.name />
                    <Button
                        variant=ButtonVariant::Ghost
                        on_click=move |_: ev::MouseEvent| session.go_to(Step::SignIn)
                    >
                        <LogOutIcon />
                        "Sign out"
                    </Button>
                </div>
            </header>
            <main class="mx-auto flex w-full max-w-2xl flex-col gap-6">
                <StepTitle title=title takes_focus=true>
                    {left_line}
                </StepTitle>
                <section
                    aria-label="House list"
                    class="bg-card hairline-ring ring-border rounded-xl p-2"
                >
                    <form on:submit=add class="flex items-center gap-2 p-1.5">
                        <Input
                            attr:aria-label="Add something to the list"
                            attr:placeholder="Add something for the house"
                            value=draft
                            on_value_change=move |next: String| draft.set(next)
                            class="min-w-0 flex-1"
                        />
                        <Button r#type="submit" size=ButtonSize::Lg disabled=is_draft_empty>
                            <PlusIcon />
                            "Add"
                        </Button>
                    </form>
                    {empty_view}
                    <ul>
                        <For
                            each=move || chores.get()
                            key=|chore| chore.id
                            children=move |chore| chore_row(chore, chores)
                        />
                    </ul>
                </section>
                {clear_view}
            </main>
        </div>
    }
}
