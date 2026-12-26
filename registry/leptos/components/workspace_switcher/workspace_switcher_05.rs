use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, ChevronsUpDownIcon, PlusIcon};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace, count_text,
};

const FIRST_WORKSPACES: [&str; 3] = ["Halden", "Harbor Freight Co", "Side projects"];

const WORK_MS: u64 = 900;

const MAX_LETTERS: usize = 30;

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-4 [&_svg]:shrink-0";

const FORM: &str = "flex flex-col gap-3 p-2 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-x-2 starting:opacity-0 motion-reduce:transition-none";

fn problem_of(name: &str, workspaces: &[String]) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Give the workspace a name".to_string());
    }
    if trimmed.chars().count() > MAX_LETTERS {
        return Some("Use 30 letters or fewer".to_string());
    }
    let wanted = trimmed.to_lowercase();
    let is_taken = workspaces.iter().any(|name| name.to_lowercase() == wanted);
    if is_taken {
        return Some("You already have a workspace with this name".to_string());
    }
    None
}

#[component]
fn CreateForm(
    workspaces: RwSignal<Vec<String>>,
    on_create: Callback<String>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let is_working = RwSignal::new(false);
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let field = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        if let Some(field) = field.get() {
            let _ = field.focus();
        }
    });
    Effect::new(move |_| {
        if !is_working.get() {
            return;
        }
        let finish = move || {
            let created = name.with_untracked(|name| name.trim().to_string());
            on_create.run(created);
        };
        let timer = start_timeout(finish, WORK_MS);
        on_cleanup(move || timer.clear());
    });
    let change_name = move |text: String| {
        name.set(text);
        error.set(None);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_working.get_untracked() {
            return;
        }
        let typed = name.get_untracked();
        let problem = workspaces.with_untracked(|workspaces| problem_of(&typed, workspaces));
        let is_ready = problem.is_none();
        error.set(problem);
        is_working.set(is_ready);
    };
    view! {
        <form novalidate=true on:submit=submit class=FORM>
            <Field invalid=has_error class="gap-0">
                <FieldLabel class="mb-1.5">"Name of the workspace"</FieldLabel>
                <Input
                    attr:placeholder="Autumn fair"
                    attr:autocomplete="off"
                    disabled=is_working
                    value=name
                    on_value_change=change_name
                    node_ref=field
                />
                <ErrorPresence error=error />
            </Field>
            <div class="grid grid-cols-2 gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    disabled=is_working
                    on_click=move |_: ev::MouseEvent| on_cancel.run(())
                >
                    "Back"
                </Button>
                <SubmitButton
                    label="Create"
                    working_label="Creating"
                    is_working=is_working
                />
            </div>
        </form>
    }
}

#[component]
fn WorkspaceRow(name: String, chosen: RwSignal<String>, is_open: RwSignal<bool>) -> impl IntoView {
    let own_name = StoredValue::new(name.clone());
    let is_chosen = move || chosen.get() == own_name.get_value();
    let choose = move |_: ev::MouseEvent| {
        chosen.set(own_name.get_value());
        is_open.set(false);
    };
    view! {
        <button
            type="button"
            class=ROW
            aria-pressed=move || is_chosen().to_string()
            on:click=choose
        >
            <MeshTile seed=name.clone() size=MeshTileSize::Sm class="size-5 rounded-sm" />
            <span class="min-w-0 flex-1 truncate">{name}</span>
            <Show when=is_chosen>
                <CheckIcon />
            </Show>
        </button>
    }
}

#[component]
pub fn WorkspaceSwitcher05() -> impl IntoView {
    let workspaces = RwSignal::new(FIRST_WORKSPACES.map(String::from).to_vec());
    let chosen = RwSignal::new(FIRST_WORKSPACES[0].to_string());
    let is_open = RwSignal::new(false);
    let is_creating = RwSignal::new(false);
    let hint = Signal::derive(move || {
        let count = workspaces.with(Vec::len) as u32;
        count_text(count, "workspace", "workspaces")
    });
    let follow_open = move |(next, _): (bool, OpenChangeReason)| {
        is_open.set(next);
        if next {
            is_creating.set(false);
        }
    };
    let create = Callback::new(move |name: String| {
        workspaces.update(|workspaces| workspaces.push(name.clone()));
        chosen.set(name);
        is_creating.set(false);
        is_open.set(false);
        toast::success("Workspace created", ToastOptions::new());
    });
    let cancel = Callback::new(move |()| is_creating.set(false));
    let list = move || {
        view! {
            <div class="flex flex-col gap-px">
                <For each=move || workspaces.get() key=|name| name.clone() let:name>
                    <WorkspaceRow name=name chosen=chosen is_open=is_open />
                </For>
                <button type="button" class=ROW on:click=move |_| is_creating.set(true)>
                    <PlusIcon class="text-muted-foreground mx-0.5" />
                    "New workspace"
                </button>
            </div>
        }
    };
    view! {
        <div class="w-full max-w-72">
            <Popover open=is_open on_open_change=follow_open>
                <PopoverTrigger class=SWITCH_TRIGGER>
                    <WorkspaceFace name=chosen hint=hint />
                    <ChevronsUpDownIcon class=SWITCH_CHEVRON />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="w-72 p-1">
                    <AnimatedSize axis=SizeAxis::Height>
                        <Show when=move || is_creating.get() fallback=list>
                            <CreateForm
                                workspaces=workspaces
                                on_create=create
                                on_cancel=cancel
                            />
                        </Show>
                    </AnimatedSize>
                </PopoverContent>
            </Popover>
        </div>
    }
}
