pub mod motion_parts;
pub mod project_rows;

use leptos::prelude::*;
use ndekoui_leptos::icons::{FolderPlusIcon, PlusIcon};
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
    use_swap,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;

use self::motion_parts::fade_presence;
use self::project_rows::{DraftProjectRow, Project, ProjectRow};

const WORKSPACE_NAME: &str = "Mossline";

const EMPTY_SLOT: &str = "empty";

const LIST_SLOT: &str = "list";

const DRAFT_KEY: &str = "draft";

const LIST: &str = "bg-card hairline-ring ring-border hairline-divide-y divide-border overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A row of the list: the draft a new project is named in, or a project.
#[derive(Clone, PartialEq)]
enum ListRow {
    Draft,
    Project(Project),
}

fn project_count_of(count: usize) -> String {
    if count == 0 {
        return "No projects".to_string();
    }
    if count == 1 {
        return "1 project".to_string();
    }
    format!("{count} projects")
}

fn slot_of(shows_list: bool) -> &'static str {
    if shows_list {
        return LIST_SLOT;
    }
    EMPTY_SLOT
}

fn row_key_of(row: &ListRow) -> String {
    match row {
        ListRow::Draft => DRAFT_KEY.to_string(),
        ListRow::Project(project) => project.id.clone(),
    }
}

fn list_rows_of(is_creating: bool, projects: &[Project]) -> Vec<ListRow> {
    let mut rows = Vec::new();
    if is_creating {
        rows.push(ListRow::Draft);
    }
    let project_rows = projects.iter().cloned().map(ListRow::Project);
    rows.extend(project_rows);
    rows
}

/// A list that leaves keeps the rows it last drew, as React keeps the
/// element it rendered last while it leaves.
fn kept_rows_of(current: Vec<ListRow>, previous: &[ListRow]) -> Vec<ListRow> {
    if !current.is_empty() {
        return current;
    }
    previous.to_vec()
}

fn list_row_view_of(
    row: PresenceItem<String, ListRow>,
    on_create: Callback<String>,
    on_cancel: Callback<()>,
    on_delete: Callback<String>,
) -> AnyView {
    match row.item {
        ListRow::Draft => view! {
            <DraftProjectRow presence=row.presence on_create=on_create on_cancel=on_cancel />
        }
        .into_any(),
        ListRow::Project(project) => view! {
            <ProjectRow project=project presence=row.presence on_delete=on_delete />
        }
        .into_any(),
    }
}

#[component]
fn EmptyProjects(on_create: Callback<()>) -> impl IntoView {
    view! {
        <div class="hairline-border border-foreground/20 flex flex-col items-center rounded-xl border-dashed px-6 py-12 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <FolderPlusIcon />
            </span>
            <p class="text-muted-foreground mt-4 max-w-sm text-[13px] text-balance">
                {WORKSPACE_NAME}
                " has no projects yet, create one to group the tasks behind a goal"
            </p>
            <Button on_click=move |_| on_create.run(()) class="mt-4">
                <PlusIcon />
                "Create project"
            </Button>
        </div>
    }
}

/// The slot below the header, fading between the empty state and the list.
#[component]
fn SwapSlot(
    shown: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    projects: RwSignal<Vec<Project>>,
    is_creating: RwSignal<bool>,
    on_start: Callback<()>,
    on_create: Callback<String>,
    on_cancel: Callback<()>,
    on_delete: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let style = move || presence.style();
    if shown == EMPTY_SLOT {
        return view! {
            <div style=style node_ref=presence.node()>
                <EmptyProjects on_create=on_start />
            </div>
        }
        .into_any();
    }
    let shown_rows = Memo::new(move |previous: Option<&Vec<ListRow>>| {
        let is_draft_shown = is_creating.get();
        let current = projects.with(|projects| list_rows_of(is_draft_shown, projects));
        let Some(previous) = previous else {
            return current;
        };
        kept_rows_of(current, previous)
    });
    let rows = use_presence_list(shown_rows, row_key_of, PresenceMode::Sync);
    view! {
        <ul aria-label="Projects" class=LIST style=style node_ref=presence.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                {list_row_view_of(row, on_create, on_cancel, on_delete)}
            </For>
        </ul>
    }
    .into_any()
}

/// A project list with nothing in it yet: one sentence on what is missing and
/// the action that adds the first project, which then takes the place of the
/// empty slot.
#[component]
pub fn EmptyStates01() -> impl IntoView {
    let projects = RwSignal::new(Vec::<Project>::new());
    let is_creating = RwSignal::new(false);
    let next_id = RwSignal::new(1_u32);
    let has_projects = Memo::new(move |_| projects.with(|projects| !projects.is_empty()));
    let slot = Memo::new(move |_| {
        let shows_list = has_projects.get() || is_creating.get();
        slot_of(shows_list)
    });
    let start_creating = Callback::new(move |()| is_creating.set(true));
    let cancel_creating = Callback::new(move |()| is_creating.set(false));
    let create = Callback::new(move |name: String| {
        let number = next_id.get_untracked();
        let id = format!("project-{number}");
        let project = Project { id, name };
        projects.update(|current| current.insert(0, project));
        next_id.update(|current| *current += 1);
        is_creating.set(false);
    });
    let remove = Callback::new(move |project_id: String| {
        projects.update(|current| current.retain(|project| project.id != project_id));
    });
    let count = move || projects.with(|projects| project_count_of(projects.len()));
    let swap = use_swap(slot, |slot: &&'static str| *slot);
    let swap_motion = Signal::stored(fade_presence());
    view! {
        <div class="bg-background text-foreground min-h-svh px-4 py-8 sm:px-8 sm:py-10">
            <div class="mx-auto max-w-2xl">
                <div class="flex h-8 items-center justify-between gap-3">
                    <div class="min-w-0">
                        <h1 class="text-sm font-semibold">"Projects"</h1>
                        <p class="text-muted-foreground text-xs">{count}</p>
                    </div>
                    <Show when=move || has_projects.get()>
                        <Button
                            on_click=move |_| start_creating.run(())
                            disabled=move || is_creating.get()
                        >
                            <PlusIcon />
                            "New project"
                        </Button>
                    </Show>
                </div>
                <AnimatedSize class="mt-5">
                    <div class="relative">
                        <For each=move || swap.rows() key=|row| row.key let:row>
                            <SwapSlot
                                shown=row.item
                                presence=row.presence
                                motion=swap_motion
                                projects=projects
                                is_creating=is_creating
                                on_start=start_creating
                                on_create=create
                                on_cancel=cancel_creating
                                on_delete=remove
                            />
                        </For>
                    </div>
                </AnimatedSize>
            </div>
        </div>
    }
}
