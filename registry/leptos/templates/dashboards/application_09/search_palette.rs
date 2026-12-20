use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{IconProps, SearchIcon, ShieldCheckIcon};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_ORDER, AgentId, NavGroup, NavItem, PageId, agent_of};

const SEARCH_FIELD: &str = "text-muted-foreground hidden h-8 w-56 cursor-pointer items-center gap-2 px-2.5 text-start @2xl/app:flex";

fn heading_of(group: &NavGroup) -> &'static str {
    let Some(label) = group.label else {
        return "Pages";
    };
    label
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
        let items = group.items.iter();
        let item_of = move |item| page_item_of(group, item, on_open_change, on_navigate);
        let items = items.map(item_of);
        items.collect_view()
    };
    view! { <CommandGroup heading=heading_of(group)>{items}</CommandGroup> }
}

fn agent_item_of(agent_id: AgentId, go_to_agents: Callback<String>) -> impl IntoView + use<> {
    let agent = agent_of(agent_id);
    let value = format!("agent {}", agent.name);
    let color = series_color_of(agent.series);
    view! {
        <CommandItem value=value on_select=go_to_agents>
            <MeshTile seed=agent.name color=color size=MeshTileSize::Sm />
            {agent.name}
        </CommandItem>
    }
}

/// The search of the top bar: an icon on narrow screens, a field with its
/// shortcut on wide ones. Both open the palette.
#[component]
pub fn SearchTrigger(on_open: Callback<()>) -> impl IntoView {
    let field_class = cn(&[CONTROL_RECIPE, SEARCH_FIELD]);
    let open_from_icon = move |_: MouseEvent| on_open.run(());
    let open_from_field = move |_| on_open.run(());
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label="Search"
            on_click=open_from_icon
            class="text-muted-foreground @2xl/app:hidden"
        >
            <SearchIcon />
        </Button>
        <button type="button" on:click=open_from_field class=field_class>
            <SearchIcon class="size-4 shrink-0" />
            <span class="min-w-0 flex-1 truncate">"Search"</span>
            <Kbd>"⌘K"</Kbd>
        </button>
    }
}

/// The palette: review the requests while some wait, go to a page, or
/// find an agent.
#[component]
pub fn SearchPalette(
    #[prop(into)] open: Signal<bool>,
    groups: &'static [NavGroup],
    #[prop(into)] can_review: Signal<bool>,
    on_open_change: Callback<bool>,
    on_navigate: Callback<PageId>,
    on_review: Callback<()>,
) -> impl IntoView {
    let review = Callback::new(move |_: String| {
        on_open_change.run(false);
        on_review.run(());
    });
    let go_to_agents = Callback::new(move |_: String| {
        on_open_change.run(false);
        on_navigate.run(PageId::Agents);
    });
    // Built inside the list, so the groups see its context.
    let page_groups = move || {
        let page_groups = groups.iter();
        let group_of = |group| page_group_of(group, on_open_change, on_navigate);
        let page_groups = page_groups.map(group_of);
        page_groups.collect_view()
    };
    let agent_items = move || {
        let agents = AGENT_ORDER.iter();
        let item_of = |agent_id: &AgentId| agent_item_of(*agent_id, go_to_agents);
        let agents = agents.map(item_of);
        agents.collect_view()
    };
    view! {
        <CommandDialog
            open=open
            on_open_change=on_open_change
            title="Search"
            description="Go to a page, an agent or a request"
        >
            <CommandInput placeholder="Go to a page, an agent or a request" />
            <CommandList>
                <CommandEmpty>"Nothing matches. Try the name of an agent."</CommandEmpty>
                <Show when=move || can_review.get()>
                    <CommandGroup heading="Actions">
                        <CommandItem on_select=review>
                            <ShieldCheckIcon />
                            "Review requests"
                        </CommandItem>
                    </CommandGroup>
                </Show>
                {page_groups}
                <CommandGroup heading="Agents">{agent_items}</CommandGroup>
            </CommandList>
        </CommandDialog>
    }
}
