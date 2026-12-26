use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ChevronRightIcon, ChevronsUpDownIcon};
use ndekoui_leptos::position::Align;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace, count_text,
};

struct Organisation {
    name: &'static str,
    projects: &'static [&'static str],
}

static ORGANISATIONS: [Organisation; 4] = [
    Organisation {
        name: "Halden",
        projects: &[
            "Online store",
            "Warehouse app",
            "Brand site",
            "Price engine",
        ],
    },
    Organisation {
        name: "Harbor Freight Co",
        projects: &["Parcel tracking", "Driver app"],
    },
    Organisation {
        name: "Kestrel Studio",
        projects: &["Portfolio"],
    },
    Organisation {
        name: "Side projects",
        projects: &[],
    },
];

fn organisation_of(name: &str) -> &'static Organisation {
    let found = ORGANISATIONS
        .iter()
        .find(|organisation| organisation.name == name);
    found.unwrap_or(&ORGANISATIONS[0])
}

fn project_count_of(organisation: &Organisation) -> String {
    let count = organisation.projects.len() as u32;
    count_text(count, "project", "projects")
}

const PANES: &str = "grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)]";

const PANE: &str = "flex max-h-72 min-h-52 flex-col gap-px overflow-y-auto p-1.5";

const HEADING: &str = "text-muted-foreground px-2 py-1.5 text-xs font-medium";

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.07] flex h-8 w-full shrink-0 items-center gap-2 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-3.5 [&_svg]:shrink-0";

const NO_PROJECT: &str = "text-muted-foreground flex flex-1 items-center justify-center px-3 text-center text-xs text-balance";

#[component]
fn OrganisationRow(option: &'static Organisation, shown: RwSignal<&'static str>) -> impl IntoView {
    let is_shown = move || (shown.get() == option.name).to_string();
    view! {
        <button
            type="button"
            aria-pressed=is_shown
            class=ROW
            on:click=move |_| shown.set(option.name)
        >
            <MeshTile seed=option.name size=MeshTileSize::Sm class="size-4 rounded-[4px]" />
            <span class="min-w-0 flex-1 truncate">{option.name}</span>
            <ChevronRightIcon />
        </button>
    }
}

#[component]
pub fn WorkspaceSwitcher03() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let shown = RwSignal::new(ORGANISATIONS[0].name);
    let owner = RwSignal::new(ORGANISATIONS[0].name);
    let project = RwSignal::new(ORGANISATIONS[0].projects[1]);
    let follow_open = move |(next, _): (bool, OpenChangeReason)| {
        is_open.set(next);
        if next {
            shown.set(owner.get_untracked());
        }
    };
    let choose = move |option: &'static str| {
        project.set(option);
        owner.set(shown.get_untracked());
        is_open.set(false);
    };
    let organisation_rows = move || {
        let rows = ORGANISATIONS
            .iter()
            .map(move |option| view! { <OrganisationRow option=option shown=shown /> });
        rows.collect_view()
    };
    let project_rows = move || {
        let organisation = organisation_of(shown.get());
        if organisation.projects.is_empty() {
            return view! { <p class=NO_PROJECT>"This organisation has no project yet"</p> }
                .into_any();
        }
        let rows = organisation.projects.iter().copied().map(move |option| {
            let is_chosen = move || project.get() == option;
            view! {
                <button
                    type="button"
                    aria-pressed=move || is_chosen().to_string()
                    class=ROW
                    on:click=move |_| choose(option)
                >
                    <span class="min-w-0 flex-1 truncate">{option}</span>
                    <Show when=is_chosen>
                        <CheckIcon />
                    </Show>
                </button>
            }
        });
        rows.collect_view().into_any()
    };
    let name = Signal::derive(move || project.get().to_string());
    let hint = Signal::derive(move || owner.get().to_string());
    let message = Signal::derive(move || format!("{} in {} is open", project.get(), owner.get()));
    view! {
        <div class="w-full max-w-72">
            <Popover open=is_open on_open_change=follow_open>
                <PopoverTrigger class=SWITCH_TRIGGER>
                    <WorkspaceFace name=name hint=hint />
                    <ChevronsUpDownIcon class=SWITCH_CHEVRON />
                </PopoverTrigger>
                <PopoverContent
                    align=Align::Start
                    class="w-[min(26rem,calc(100vw-2rem))] p-0"
                >
                    <div class=PANES>
                        <div role="group" aria-label="Organisations" class=PANE>
                            <p class=HEADING>"Organisations"</p>
                            {organisation_rows()}
                        </div>
                        <div
                            role="group"
                            aria-label=move || format!("Projects of {}", shown.get())
                            class=cn(&[PANE, "bg-foreground/[0.03]"])
                        >
                            <p class=HEADING>
                                {move || project_count_of(organisation_of(shown.get()))}
                            </p>
                            {project_rows}
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
            <LiveRegion message=message />
        </div>
    }
}
