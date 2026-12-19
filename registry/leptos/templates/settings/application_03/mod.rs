pub mod account_menu;
pub mod app_sidebar;
pub mod channel_sections;
pub mod danger_zone;
pub mod data;
pub mod notifications_page;
pub mod profile_fields;
pub mod profile_page;
pub mod role_choice;
pub mod search_palette;
pub mod settings_kit;
pub mod sidebar_parts;
pub mod top_bar;
pub mod validation;
pub mod workspace_page;
pub mod workspace_switcher;

use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::app_sidebar::AppSidebar;
use self::data::{
    CURRENT_USER_ID, NavItem, NotificationValues, PEOPLE, PageId, Person, ProfileValues,
    SETTINGS_GROUPS, WORKSPACE_FACTS, WORKSPACE_ID, Workspace, WorkspaceValues,
    initial_notifications, initial_profile, initial_workspace,
};
use self::notifications_page::NotificationsPage;
use self::profile_page::ProfilePage;
use self::search_palette::CommandPalette;
use self::top_bar::TopBar;
use self::workspace_page::WorkspacePage;

const SETTINGS_ANCESTOR: &str = "Settings";

const MAIN: &str = "bg-background md:hairline-ring md:ring-border flex min-w-0 flex-1 flex-col overflow-clip md:rounded-xl md:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn nav_item_of(page_id: PageId) -> &'static NavItem {
    let groups = SETTINGS_GROUPS.iter();
    let mut items = groups.flat_map(|group| group.items.iter());
    let found = items.find(|candidate| candidate.id == page_id);
    if let Some(item) = found {
        return item;
    }
    &SETTINGS_GROUPS[0].items[0]
}

fn person_of(person_id: &str) -> &'static Person {
    let found = PEOPLE.iter().find(|candidate| candidate.id == person_id);
    if let Some(person) = found {
        return person;
    }
    &PEOPLE[0]
}

fn workspace_of(values: &WorkspaceValues) -> Workspace {
    Workspace {
        id: WORKSPACE_ID,
        name: values.name.clone(),
        member_count: WORKSPACE_FACTS.members,
    }
}

/// Whether the key is ⌘K or Ctrl+K.
fn is_palette_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_k_key = lower_key == "k";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_k_key && has_modifier
}

/// Account and workspace settings in an app shell: a settings rail with the workspace, search
/// and the account menu, a sheet that holds it on small screens, and ⌘K for a palette of the
/// pages. The shell keeps what each page saves, so the sidebar shows the saved name, title and
/// photo, and a page opened again starts from what was saved.
#[component]
pub fn Application03() -> impl IntoView {
    let active_page_id = RwSignal::new(PageId::Profile);
    let is_navigation_open = RwSignal::new(false);
    let is_palette_open = RwSignal::new(false);
    let profile = RwSignal::new(initial_profile());
    let notifications = RwSignal::new(initial_notifications());
    let workspace_values = RwSignal::new(initial_workspace());
    let person = person_of(CURRENT_USER_ID);
    let active_page = Signal::derive(move || nav_item_of(active_page_id.get()));
    let workspace = Signal::derive(move || workspace_values.with(workspace_of));
    let workspace_name = Signal::derive(move || workspace.with(|current| current.name.clone()));
    let account_name = Signal::derive(move || profile.with(|values| values.name.clone()));
    let account_role = Signal::derive(move || profile.with(|values| values.title.clone()));
    let account_photo = Signal::derive(move || profile.with(|values| values.photo.clone()));
    let ancestor = Some(SETTINGS_ANCESTOR.to_string());

    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        let shortcut = window_event_listener(ev::keydown, move |event| {
            if is_palette_shortcut(&event) {
                event.prevent_default();
                is_palette_open.update(|is_open| *is_open = !*is_open);
            }
        });
        on_cleanup(move || shortcut.remove());
    });

    let navigate = Callback::new(move |page_id: PageId| {
        active_page_id.set(page_id);
        is_navigation_open.set(false);
    });
    let open_search = Callback::new(move |()| {
        is_navigation_open.set(false);
        is_palette_open.set(true);
    });
    let open_navigation = Callback::new(move |()| is_navigation_open.set(true));
    let change_navigation = Callback::new(move |next: bool| is_navigation_open.set(next));
    let change_palette = Callback::new(move |next: bool| is_palette_open.set(next));
    let save_profile = Callback::new(move |values: ProfileValues| profile.set(values));
    let save_notifications =
        Callback::new(move |values: NotificationValues| notifications.set(values));
    let save_workspace = Callback::new(move |values: WorkspaceValues| workspace_values.set(values));

    // The sidebar shows twice, beside the page and in the sheet of small screens.
    let app_sidebar = move || {
        view! {
            <AppSidebar
                workspace=workspace
                groups=SETTINGS_GROUPS
                active_page_id=active_page_id
                person=person
                name=account_name
                role=account_role
                photo=account_photo
                on_navigate=navigate
                on_open_search=open_search
            />
        }
        .into_any()
    };
    let sidebar = view! {
        <aside aria-label="Sidebar" class="hidden w-60 shrink-0 pr-2 md:block">
            {app_sidebar()}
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
                {app_sidebar()}
            </SheetContent>
        </Sheet>
    }
    .into_any();
    // Each page starts from what was saved when it opens, so the values are read untracked: a
    // save does not draw the page again.
    let pages = view! {
        <Show when=move || active_page_id.get() == PageId::Profile>
            <ProfilePage
                values=profile.get_untracked()
                workspace_name=workspace_name
                on_saved=save_profile
            />
        </Show>
        <Show when=move || active_page_id.get() == PageId::Notifications>
            <NotificationsPage values=notifications.get_untracked() on_saved=save_notifications />
        </Show>
        <Show when=move || active_page_id.get() == PageId::Workspace>
            <WorkspacePage values=workspace_values.get_untracked() on_saved=save_workspace />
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
                    on_open_navigation=open_navigation
                />
                {pages}
            </main>
            <CommandPalette
                open=is_palette_open
                on_open_change=change_palette
                groups=SETTINGS_GROUPS
                on_navigate=navigate
            />
        </div>
    }
}
