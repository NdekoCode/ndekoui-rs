use leptos::prelude::*;
use ndekoui_leptos::icons::{FolderIcon, HomeIcon, InboxIcon, LockIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;

use super::data::{
    ADDRESS_HOST, FALLBACK_PERSON, FALLBACK_WORKSPACE, initial_of, projects_of, shown_or,
};
use super::rules::slug_of;

const WINDOW: &str = "bg-card hairline-ring ring-border w-full max-w-2xl overflow-hidden rounded-xl shadow-lg shadow-black/5";

const PROJECT: &str = "bg-foreground/[0.035] flex items-center gap-3 rounded-lg p-3 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0";

const NAV_ROW: &str =
    "text-muted-foreground flex items-center gap-2 rounded-md px-2 py-1.5 text-[13px]";

fn address_of(workspace: &str) -> String {
    let slug = slug_of(workspace);
    if slug.is_empty() {
        return format!("your-workspace.{ADDRESS_HOST}");
    }
    format!("{slug}.{ADDRESS_HOST}")
}

fn project_view(project: &'static str, fill: Signal<String>) -> impl IntoView {
    view! {
        <div class=PROJECT>
            <span
                class="flex size-7 shrink-0 items-center justify-center rounded-md text-white transition-colors duration-200"
                style=move || fill.get()
            >
                <FolderIcon class="size-3.5" />
            </span>
            <span class="truncate text-[13px] font-medium">{project}</span>
        </div>
    }
}

#[component]
pub fn WorkspaceView(
    workspace: RwSignal<String>,
    person: RwSignal<String>,
    color: RwSignal<String>,
    team: RwSignal<String>,
) -> impl IntoView {
    let workspace_name =
        Signal::derive(move || workspace.with(|text| shown_or(text, FALLBACK_WORKSPACE)));
    let person_name = Signal::derive(move || person.with(|text| shown_or(text, FALLBACK_PERSON)));
    let address = move || workspace.with(|text| address_of(text));
    let initial = Signal::derive(move || workspace_name.with(|name| initial_of(name)));
    let fill = Signal::derive(move || format!("background:{}", color.get()));
    let team_line = move || format!("{} team, owned by {}", team.get(), person_name.get());
    let projects = move || {
        let projects = team.with(|team| projects_of(team));
        let rows = projects
            .into_iter()
            .map(|project| project_view(project, fill));
        rows.collect_view()
    };
    view! {
        <div class=WINDOW>
            <div class="flex items-center gap-3 px-4 py-3">
                <div class="bg-foreground/[0.05] text-muted-foreground mx-auto flex min-w-0 max-w-full items-center gap-1.5 rounded-full px-3 py-1 text-xs">
                    <LockIcon class="size-3 shrink-0" />
                    <span class="truncate">{address}</span>
                </div>
            </div>
            <div class="grid min-h-80 sm:grid-cols-[12rem_minmax(0,1fr)]">
                <div class="bg-sidebar hidden flex-col gap-1 p-3 sm:flex">
                    <div class="flex items-center gap-2 px-1 pb-3">
                        <span
                            class="flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-semibold text-white transition-colors duration-200"
                            style=move || fill.get()
                        >
                            <Swap swap_key=initial>{move || initial.get()}</Swap>
                        </span>
                        <span class="truncate text-[13px] font-semibold">
                            {move || workspace_name.get()}
                        </span>
                    </div>
                    <span class=NAV_ROW>
                        <HomeIcon class="size-4" />
                        "Home"
                    </span>
                    <span class=NAV_ROW>
                        <InboxIcon class="size-4" />
                        "Inbox"
                    </span>
                    <div class="mt-auto flex items-center gap-2 px-1 pt-6">
                        <Avatar seed=person_name class="size-6" />
                        <span class="text-muted-foreground truncate text-xs">
                            {move || person_name.get()}
                        </span>
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-4 p-5">
                    <div class="min-w-0">
                        <p class="truncate text-base font-semibold">
                            {move || workspace_name.get()}
                        </p>
                        <p class="text-muted-foreground truncate text-xs">{team_line}</p>
                    </div>
                    <div class="flex flex-col gap-2">{projects}</div>
                </div>
            </div>
        </div>
    }
}
