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

use gpui::Role;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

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

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .md(|look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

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

fn follow_shortcut(script: CopyValue<Option<Script>>, is_palette_open: Signal<bool>) {
    let running = follow_shortcut_script();
    script.set(Some(running));
    spawn(run_shortcut(running, is_palette_open));
}

async fn run_shortcut(script: Script, is_palette_open: Signal<bool>) {
    loop {
        let received = script.recv::<String>().await;
        if received.is_err() {
            return;
        }
        is_palette_open.toggle();
    }
}

fn stop_shortcut(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

pub struct Application03 {
    key: Key,
}

component!(Application03);
ndekoui_gpui::default_new!(Application03);

#[allow(dead_code)]
impl Application03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_page_id = use_signal(window, cx, || PageId::Profile);
        let is_navigation_open = use_signal(window, cx, || false);
        let is_palette_open = use_signal(window, cx, || false);
        let profile = use_signal(window, cx, initial_profile);
        let notifications = use_signal(window, cx, initial_notifications);
        let workspace_values = use_signal(window, cx, initial_workspace);
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let is_palette_open = is_palette_open.clone();
            let script = script.clone();
            move || follow_shortcut(script, is_palette_open)
        });
        use_drop(window, cx, move || stop_shortcut(script));

        let navigate = use_callback(window, cx, {
            let active_page_id = active_page_id.clone();
            let is_navigation_open = is_navigation_open.clone();
            move |page_id: PageId| {
                active_page_id.set(page_id);
                is_navigation_open.set(false);
            }
        });
        let open_search = use_callback(window, cx, {
            let is_navigation_open = is_navigation_open.clone();
            let is_palette_open = is_palette_open.clone();
            move |()| {
                is_navigation_open.set(false);
                is_palette_open.set(true);
            }
        });

        let current_page_id = active_page_id();
        let active_page = nav_item_of(current_page_id);
        let person = person_of(CURRENT_USER_ID);
        let saved_profile = profile();
        let saved_notifications = notifications();
        let saved_workspace = workspace_values();
        let workspace = workspace_of(&saved_workspace);
        let workspace_name = workspace.name.clone();
        let account_name = saved_profile.name.clone();
        let account_role = saved_profile.title.clone();
        let account_photo = saved_profile.photo.clone();
        let ancestor = Some(SETTINGS_ANCESTOR.to_string());
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .h(vh(100.0))
                    .min_h_0()
                    .w_full()
                    .md(|look| look.p_2()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .w(rems(15.0))
                            .flex_shrink_0()
                            .pr_2()
                            .md(|look| look.block()),
                    )
                    .role(Role::Complementary)
                    .aria_label("Sidebar")
                    .child(
                        AppSidebar::new(
                            workspace.clone(),
                            SETTINGS_GROUPS,
                            current_page_id,
                            person,
                        )
                        .name(account_name.clone())
                        .role(account_role.clone())
                        .photo(account_photo.clone())
                        .on_navigate({
                            let navigate = navigate.clone();
                            move |event| navigate.call(event)
                        })
                        .on_open_search({
                            let open_search = open_search.clone();
                            move |event| open_search.call(event)
                        }),
                    ),
            )
            .child(
                Sheet::new()
                    .open(is_navigation_open())
                    .on_open_change({
                        let is_navigation_open = is_navigation_open.clone();
                        move |next: bool| is_navigation_open.set(next)
                    })
                    .child(
                        SheetContent::new()
                            .look(Look::new().bg(theme().sidebar).w_72().gap_0().p_2())
                            .side(SheetSide::Left)
                            .show_close_button(false)
                            .child(
                                SheetTitle::new()
                                    .look(Look::new().sr_only())
                                    .child("Navigation"),
                            )
                            .child(
                                AppSidebar::new(
                                    workspace,
                                    SETTINGS_GROUPS,
                                    current_page_id,
                                    person,
                                )
                                .name(account_name)
                                .role(account_role)
                                .photo(account_photo)
                                .on_navigate({
                                    let navigate = navigate.clone();
                                    move |event| navigate.call(event)
                                })
                                .on_open_search(move |event| open_search.call(event)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(main_look())
                    .role(Role::Main)
                    .child(
                        TopBar::new(active_page, PEOPLE)
                            .when_some(ancestor, |parent, ancestor| parent.ancestor(ancestor))
                            .on_open_navigation(move |()| is_navigation_open.set(true)),
                    )
                    .when(current_page_id == PageId::Profile, |parent| {
                        parent.child(
                            ProfilePage::new(saved_profile)
                                .workspace_name(workspace_name)
                                .on_saved(move |values: ProfileValues| profile.set(values)),
                        )
                    })
                    .when(current_page_id == PageId::Notifications, |parent| {
                        parent.child(
                            NotificationsPage::new(saved_notifications).on_saved(
                                move |values: NotificationValues| notifications.set(values),
                            ),
                        )
                    })
                    .when(current_page_id == PageId::Workspace, |parent| {
                        parent.child(
                            WorkspacePage::new(saved_workspace).on_saved(
                                move |values: WorkspaceValues| workspace_values.set(values),
                            ),
                        )
                    }),
            )
            .child(
                CommandPalette::new(SETTINGS_GROUPS)
                    .open(is_palette_open())
                    .on_open_change(move |next: bool| is_palette_open.set(next))
                    .on_navigate(move |event| navigate.call(event)),
            )
    }
}

pub(super) fn follow_shortcut_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_wanted = pressed.has_command() && pressed.is_letter("k");
            if is_wanted {
                let _ = item.send("palette".to_string());
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
