pub mod account_menu;
pub mod app_sidebar;
pub mod chart_kit;
pub mod data;
pub mod day_bars;
pub mod duration_figure;
pub mod goal_card;
pub mod health_figures;
pub mod metric_strip;
pub mod overview_figures;
pub mod overview_page;
pub mod project_health_page;
pub mod project_ranking;
pub mod report_frame;
pub mod search_palette;
pub mod sidebar_parts;
pub mod top_bar;
pub mod trend_chart;
pub mod weekly_figures;
pub mod weekly_report_page;
pub mod workspace_switcher;
pub mod workstream_table;

use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::app_sidebar::AppSidebar;
use self::data::{
    CURRENT_USER_ID, NAV_GROUPS, NavGroup, NavItem, PEOPLE, PageId, WORKSPACES, person_of,
};
use self::overview_page::OverviewPage;
use self::project_health_page::ProjectHealthPage;
use self::search_palette::CommandPalette;
use self::top_bar::TopBar;
use self::weekly_report_page::WeeklyReportPage;

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn nav_item_of(page_id: PageId) -> &'static NavItem {
    let groups = NAV_GROUPS.iter();
    let mut items = groups.flat_map(|group| group.items.iter());
    let found = items.find(|candidate| candidate.id == page_id);
    found.unwrap_or(&NAV_GROUPS[0].items[0])
}

fn has_page(group: &NavGroup, page_id: PageId) -> bool {
    let mut items = group.items.iter();
    items.any(|item| item.id == page_id)
}

fn ancestor_of(page_id: PageId, workspace_name: &'static str) -> Option<&'static str> {
    let mut groups = NAV_GROUPS.iter();
    let group = groups.find(|candidate| has_page(candidate, page_id))?;
    if let Some(team) = group.team {
        return Some(team.name);
    }
    let has_label = group.label.is_some();
    if has_label {
        return Some(workspace_name);
    }
    None
}

fn sidebar_content_class_of(is_hidden: bool) -> String {
    if is_hidden {
        return "h-full p-0 w-0".to_string();
    }
    "h-full p-0".to_string()
}

/// Whether the key is ⌘K or Ctrl+K.
fn is_palette_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_k_key = lower_key == "k";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_k_key && has_modifier
}

/// Team reports in an app shell: the overview of the workspace, the team's weekly report and
/// the health of a project, behind a sidebar on the window colour with search and an account
/// menu. ⌘K opens the palette of the reports.
#[component]
pub fn Application02() -> impl IntoView {
    let active_page_id = RwSignal::new(PageId::Overview);
    let is_sidebar_hidden = RwSignal::new(false);
    let is_navigation_open = RwSignal::new(false);
    let is_palette_open = RwSignal::new(false);
    let workspace = &WORKSPACES[0];
    let active_page = Signal::derive(move || nav_item_of(active_page_id.get()));
    let ancestor = Signal::derive(move || ancestor_of(active_page_id.get(), workspace.name));
    let current_user = person_of(CURRENT_USER_ID);
    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        let shortcuts = window_event_listener(ev::keydown, move |event| {
            if !is_palette_shortcut(&event) {
                return;
            }
            event.prevent_default();
            is_palette_open.update(|is_open| *is_open = !*is_open);
        });
        on_cleanup(move || shortcuts.remove());
    });
    let navigate = Callback::new(move |page_id: PageId| {
        active_page_id.set(page_id);
        is_navigation_open.set(false);
    });
    let open_search = Callback::new(move |()| {
        is_navigation_open.set(false);
        is_palette_open.set(true);
    });
    // One workspace: choosing it keeps it.
    let keep_workspace = Callback::new(|_: &'static str| ());
    let hide_sidebar = Callback::new(move |()| is_sidebar_hidden.set(true));
    let show_sidebar = Callback::new(move |()| is_sidebar_hidden.set(false));
    let open_navigation = Callback::new(move |()| is_navigation_open.set(true));
    let change_navigation = Callback::new(move |next: bool| is_navigation_open.set(next));
    let change_palette = Callback::new(move |next: bool| is_palette_open.set(next));
    let content_class = Signal::derive(move || sidebar_content_class_of(is_sidebar_hidden.get()));
    let is_sidebar_inert = move || is_sidebar_hidden.get();
    let sidebar = view! {
        <aside aria-label="Sidebar" class="hidden shrink-0 md:block">
            <AnimatedSize
                axis=SizeAxis::Width
                class="m-0 h-full"
                content_class=content_class
                attr:inert=is_sidebar_inert
            >
                <div class="h-full w-60 pr-2">
                    <AppSidebar
                        workspaces=WORKSPACES
                        workspace=workspace
                        on_workspace_change=keep_workspace
                        groups=NAV_GROUPS
                        active_page_id=active_page_id
                        person=current_user
                        on_navigate=navigate
                        on_open_search=open_search
                        on_hide=hide_sidebar
                    />
                </div>
            </AnimatedSize>
        </aside>
    }
    .into_any();
    let navigation_sheet = view! {
        <Sheet open=is_navigation_open on_open_change=change_navigation>
            <SheetContent
                side=SheetSide::Left
                show_close_button=false
                class="bg-sidebar w-72 gap-0 p-2"
            >
                <SheetTitle class="sr-only">"Navigation"</SheetTitle>
                <AppSidebar
                    workspaces=WORKSPACES
                    workspace=workspace
                    on_workspace_change=keep_workspace
                    groups=NAV_GROUPS
                    active_page_id=active_page_id
                    person=current_user
                    on_navigate=navigate
                    on_open_search=open_search
                />
            </SheetContent>
        </Sheet>
    }
    .into_any();
    let pages = view! {
        <Show when=move || active_page_id.get() == PageId::Overview>
            <OverviewPage />
        </Show>
        <Show when=move || active_page_id.get() == PageId::WeeklyReport>
            <WeeklyReportPage />
        </Show>
        <Show when=move || active_page_id.get() == PageId::ProjectHealth>
            <ProjectHealthPage />
        </Show>
    }
    .into_any();
    view! {
        <div class="bg-sidebar text-foreground flex h-dvh min-h-0 w-full md:p-2">
            {sidebar}
            {navigation_sheet}
            <main class=MAIN>
                <TopBar
                    page=active_page
                    ancestor=ancestor
                    people=PEOPLE
                    is_sidebar_hidden=is_sidebar_hidden
                    on_show_sidebar=show_sidebar
                    on_open_navigation=open_navigation
                />
                {pages}
            </main>
            <CommandPalette
                open=is_palette_open
                on_open_change=change_palette
                groups=NAV_GROUPS
                on_navigate=navigate
            />
        </div>
    }
}
