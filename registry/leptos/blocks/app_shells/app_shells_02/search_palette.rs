use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, IconProps, SearchIcon};
use ndekoui_leptos::position::Side;

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{NavGroup, NavItem, PageId};

const SEARCH_FIELD: &str = "text-muted-foreground flex h-8 min-w-0 flex-1 cursor-pointer items-center gap-2 px-2.5 text-left";

const SEARCH_ICON_BUTTON: &str =
    "text-muted-foreground flex size-8 shrink-0 cursor-pointer items-center justify-center px-0";

fn heading_of(group: &NavGroup) -> &'static str {
    if let Some(team) = group.team {
        return team.name;
    }
    if let Some(label) = group.label {
        return label;
    }
    "Personal"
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
    view! { <CommandGroup heading=heading_of(group)>{items}</CommandGroup> }
}

/// The search of the rail: an icon that names itself and its shortcut in a tooltip.
fn search_icon_of(on_open: Callback<()>) -> AnyView {
    let classes = cn(&[CONTROL_RECIPE, SEARCH_ICON_BUTTON]);
    let open_palette = move |_: MouseEvent| on_open.run(());
    view! {
        <Tooltip>
            <TooltipTrigger
                plain=true
                attr:aria-label="Search"
                on_click=open_palette
                class=classes
            >
                <SearchIcon class="size-4" />
            </TooltipTrigger>
            <TooltipContent side=Side::Right class="flex items-center gap-2">
                "Search"
                <Kbd>"⌘K"</Kbd>
            </TooltipContent>
        </Tooltip>
    }
    .into_any()
}

fn search_trigger_of(is_collapsed: bool, on_open: Callback<()>) -> AnyView {
    if is_collapsed {
        return search_icon_of(on_open);
    }
    let classes = cn(&[CONTROL_RECIPE, SEARCH_FIELD]);
    let open_palette = move |_| on_open.run(());
    view! {
        <button type="button" on:click=open_palette class=classes>
            <SearchIcon class="size-4 shrink-0" />
            <span class="min-w-0 flex-1 truncate">"Search"</span>
            <Kbd>"⌘K"</Kbd>
        </button>
    }
    .into_any()
}

/// The search field of the sidebar; it opens the command palette. On the rail it is an icon.
#[component]
pub fn SearchTrigger(
    #[prop(into)] is_collapsed: Signal<bool>,
    on_open: Callback<()>,
) -> impl IntoView {
    move || search_trigger_of(is_collapsed.get(), on_open)
}

/// The command palette: a new task, then every page of the sidebar under its group.
#[component]
pub fn CommandPalette(
    #[prop(into)] open: Signal<bool>,
    on_open_change: Callback<bool>,
    groups: &'static [NavGroup],
    on_navigate: Callback<PageId>,
    on_create_task: Callback<()>,
) -> impl IntoView {
    let create_task = Callback::new(move |_: String| {
        on_open_change.run(false);
        on_create_task.run(());
    });
    // Built inside the list, so the groups see its context.
    let page_groups = move || {
        let groups = groups
            .iter()
            .map(|group| page_group_of(group, on_open_change, on_navigate));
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
