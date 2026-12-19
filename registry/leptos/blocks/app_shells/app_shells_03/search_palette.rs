use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, IconProps, SearchIcon};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::ui::kbd::Kbd;

use super::data::{NavGroup, NavItem, PageId};

const SEARCH_TRIGGER: &str = "text-muted-foreground flex h-8 min-w-0 flex-1 cursor-pointer items-center gap-2 px-2.5 text-left";

/// The heading of a group: the team's current name, the group's label, or Personal.
fn heading_of(group: &NavGroup, team_name: &str) -> String {
    if group.team.is_some() {
        return team_name.to_string();
    }
    if let Some(label) = group.label {
        return label.to_string();
    }
    "Personal".to_string()
}

fn page_item_of(
    group: &'static NavGroup,
    item: &'static NavItem,
    on_open_change: Callback<bool>,
    on_navigate: Callback<PageId>,
) -> impl IntoView + use<> {
    let value = format!("{} {}", group.id, item.label);
    let glyph = (item.icon)(IconProps::builder().build());
    let go_to_page = Callback::new(move |_: String| {
        on_open_change.run(false);
        on_navigate.run(item.id);
    });
    view! {
        <CommandItem value=value on_select=go_to_page>
            {glyph}
            {item.label}
        </CommandItem>
    }
}

fn page_group_of(
    group: &'static NavGroup,
    team_name: &str,
    on_open_change: Callback<bool>,
    on_navigate: Callback<PageId>,
) -> impl IntoView + use<> {
    // Built inside the group, so the items see its context.
    let items = move || {
        let items = group
            .items
            .iter()
            .map(move |item| page_item_of(group, item, on_open_change, on_navigate));
        items.collect_view()
    };
    let heading = heading_of(group, team_name);
    view! { <CommandGroup heading=heading>{items}</CommandGroup> }
}

/// The search field of the sidebar; it opens the command palette.
#[component]
pub fn SearchTrigger(on_open: Callback<()>) -> impl IntoView {
    let classes = cn(&[CONTROL_RECIPE, SEARCH_TRIGGER]);
    let open_palette = move |_| on_open.run(());
    view! {
        <button type="button" on:click=open_palette class=classes>
            <SearchIcon class="size-4 shrink-0" />
            <span class="min-w-0 flex-1 truncate">"Search"</span>
            <Kbd>"⌘K"</Kbd>
        </button>
    }
}

/// The command palette: a new task, then every page of the sidebar under its group.
#[component]
pub fn CommandPalette(
    #[prop(into)] open: Signal<bool>,
    on_open_change: Callback<bool>,
    groups: &'static [NavGroup],
    #[prop(into)] team_name: Signal<String>,
    on_navigate: Callback<PageId>,
    on_create_task: Callback<()>,
) -> impl IntoView {
    let create_task = Callback::new(move |_: String| {
        on_open_change.run(false);
        on_create_task.run(());
    });
    // Built inside the list, so the groups see its context.
    let page_groups = move || {
        let name = team_name.get();
        let groups = groups
            .iter()
            .map(|group| page_group_of(group, &name, on_open_change, on_navigate));
        groups.collect_view()
    };
    view! {
        <CommandDialog
            open=open
            on_open_change=on_open_change
            title="Search"
            description="Go to a page or run an action"
        >
            <CommandInput placeholder="Go to a page or run an action" />
            <CommandList>
                <CommandEmpty>"Nothing matches. Try the name of a page."</CommandEmpty>
                <CommandGroup heading="Actions">
                    <CommandItem on_select=create_task>
                        <CircleCheckIcon />
                        "New task"
                        <CommandShortcut>"C"</CommandShortcut>
                    </CommandItem>
                </CommandGroup>
                {page_groups}
            </CommandList>
        </CommandDialog>
    }
}
