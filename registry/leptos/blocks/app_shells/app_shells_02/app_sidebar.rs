use leptos::prelude::*;
use ndekoui_leptos::motion::{LayoutSlide, TravelGroup, use_travel_group};

use super::account_menu::AccountMenu;
use super::data::{NavGroup, NavItem, PageId, Person, Workspace};
use super::quick_create_menu::{CreateKind, QuickCreateMenu};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{EntityTile, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

/// How many things wait on the pages that count them.
#[derive(Clone, Copy, PartialEq)]
pub struct PageCounts {
    pub inbox: usize,
    pub my_tasks: usize,
    pub team_tasks: usize,
}

fn count_of(counts: PageCounts, page_id: PageId) -> usize {
    match page_id {
        PageId::Inbox => counts.inbox,
        PageId::MyTasks => counts.my_tasks,
        PageId::TeamTasks => counts.team_tasks,
        _ => 0,
    }
}

fn label_text_of(group: &NavGroup) -> Option<&'static str> {
    if let Some(team) = group.team {
        return Some(team.name);
    }
    group.label
}

fn label_class_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "truncate sr-only";
    }
    "truncate"
}

fn tools_class_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "flex gap-2 flex-col";
    }
    "flex gap-2"
}

fn group_label_of(group: &'static NavGroup, is_collapsed: Signal<bool>) -> Option<AnyView> {
    let label_text = label_text_of(group)?;
    let tile = group.team.map(|team| view! { <EntityTile entity=team /> });
    let label = view! {
        <p class="text-muted-foreground flex h-6 items-center gap-2 px-2 text-xs font-medium">
            {tile}
            <span class=move || label_class_of(is_collapsed.get())>{label_text}</span>
        </p>
    };
    Some(label.into_any())
}

fn nav_row_of(
    item: &'static NavItem,
    active_page_id: Signal<PageId>,
    is_collapsed: Signal<bool>,
    counts: Signal<PageCounts>,
    indicator: TravelGroup,
    on_navigate: Callback<PageId>,
) -> impl IntoView + use<> {
    let item_id = item.id;
    let is_active = Signal::derive(move || active_page_id.get() == item_id);
    let count = Signal::derive(move || count_of(counts.get(), item_id));
    view! {
        <NavRow
            item=item
            is_active=is_active
            is_collapsed=is_collapsed
            indicator=indicator
            count=count
            on_select=on_navigate
        />
    }
}

/// The sidebar: the workspace, search and quick create, the pages by group, and the account.
/// Collapsed, it is a rail of icons whose controls slide to their places with `slide`.
#[component]
pub fn AppSidebar(
    workspaces: &'static [Workspace],
    #[prop(into)] workspace: Signal<&'static Workspace>,
    on_workspace_change: Callback<&'static str>,
    groups: &'static [NavGroup],
    #[prop(into)] active_page_id: Signal<PageId>,
    #[prop(into)] counts: Signal<PageCounts>,
    person: &'static Person,
    #[prop(into)] is_collapsed: Signal<bool>,
    slide: LayoutSlide,
    on_navigate: Callback<PageId>,
    on_open_search: Callback<()>,
    on_create: Callback<CreateKind>,
) -> impl IntoView {
    let indicator = use_travel_group();
    let group_of = move |group: &'static NavGroup| {
        let rows = group.items.iter().map(|item| {
            nav_row_of(
                item,
                active_page_id,
                is_collapsed,
                counts,
                indicator,
                on_navigate,
            )
        });
        let rows = rows.collect_view();
        let label = group_label_of(group, is_collapsed);
        view! {
            <div class="flex flex-col gap-0.5">
                {label}
                <ul class="flex flex-col gap-px">{rows}</ul>
            </div>
        }
    };
    let nav_groups = groups.iter().map(group_of);
    let nav_groups = nav_groups.collect_view();
    view! {
        <div class="flex h-full min-h-0 flex-col gap-3">
            <div class="flex flex-col gap-2">
                <div node_ref=slide.item() class="flex">
                    <WorkspaceSwitcher
                        workspaces=workspaces
                        current=workspace
                        is_collapsed=is_collapsed
                        on_select=on_workspace_change
                    />
                </div>
                <div class=move || tools_class_of(is_collapsed.get())>
                    <div node_ref=slide.item() class="flex min-w-0 flex-1">
                        <SearchTrigger is_collapsed=is_collapsed on_open=on_open_search />
                    </div>
                    <div node_ref=slide.item() class="flex">
                        <QuickCreateMenu is_collapsed=is_collapsed on_create=on_create />
                    </div>
                </div>
            </div>
            <nav
                node_ref=slide.item()
                aria-label="Main"
                class="-mx-2 flex min-h-0 flex-1 flex-col gap-4 overflow-x-hidden overflow-y-auto px-2"
            >
                {nav_groups}
            </nav>
            <AccountMenu person=person is_collapsed=is_collapsed />
        </div>
    }
}
