use gpui::FocusHandle;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{
    ArrowLeftIcon, BellIcon, ChevronRightIcon, CreditCardIcon, Icon, KeyIcon, PaletteIcon,
    SearchIcon, SettingsIcon, UserIcon, UsersIcon, WebhookIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::sidebar::parts::demo::{
    BrandRow, DemoFrame, PageBar, PageButton, PageView, glyph,
};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::input::Input;
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize,
    SidebarMenuItem, SidebarProvider, sidebar_menu_button_variants,
};

const MAIN: [&str; 5] = ["inbox", "tasks", "orders", "customers", "reports"];

struct Setting {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    hint: &'static str,
}

impl PartialEq for Setting {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

struct SettingGroup {
    label: &'static str,
    settings: &'static [Setting],
}

static SETTING_GROUPS: [SettingGroup; 3] = [
    SettingGroup {
        label: "Your account",
        settings: &[
            Setting {
                id: "profile",
                label: "Profile",
                icon: UserIcon,
                hint: "Your name, photo and time zone.",
            },
            Setting {
                id: "notifications",
                label: "Notifications",
                icon: BellIcon,
                hint: "What reaches you, and where.",
            },
            Setting {
                id: "appearance",
                label: "Appearance",
                icon: PaletteIcon,
                hint: "Theme, density and text size.",
            },
        ],
    },
    SettingGroup {
        label: "Workspace",
        settings: &[
            Setting {
                id: "members",
                label: "Members",
                icon: UsersIcon,
                hint: "Who can open this workspace.",
            },
            Setting {
                id: "billing",
                label: "Billing",
                icon: CreditCardIcon,
                hint: "Plan, card and invoices.",
            },
        ],
    },
    SettingGroup {
        label: "Developers",
        settings: &[
            Setting {
                id: "keys",
                label: "API keys",
                icon: KeyIcon,
                hint: "Keys that let your code sign in.",
            },
            Setting {
                id: "webhooks",
                label: "Webhooks",
                icon: WebhookIcon,
                hint: "Addresses we call when something changes.",
            },
        ],
    },
];

fn setting_of(id: &str) -> &'static Setting {
    let mut settings = SETTING_GROUPS.iter().flat_map(|group| group.settings);
    let found = settings.find(|setting| setting.id == id);
    found.unwrap_or(&SETTING_GROUPS[0].settings[0])
}

fn settings_matching(group: &'static SettingGroup, query: &str) -> Vec<&'static Setting> {
    let wanted = query.trim().to_lowercase();
    let found = group.settings.iter().filter(|setting| {
        let label = setting.label.to_lowercase();
        label.contains(&wanted)
    });
    found.collect()
}

fn has_match(query: &str) -> bool {
    let mut groups = SETTING_GROUPS.iter();
    groups.any(|group| !settings_matching(group, query).is_empty())
}

fn from_right_look() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_1()
        .flex_col()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.translate_x(rems(1.0)).opacity(0.0))
}

fn from_left_look() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_1()
        .flex_col()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.translate_x(rems(-1.0)).opacity(0.0))
}

fn filter_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_2()
        .size_3p5()
        .translate_y(relative(-0.5))
}

fn no_setting_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_4()
        .py_6()
        .text_center()
        .text_size(px(13.0))
}

fn pane_look() -> Look {
    Look::new()
        .flex()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .px_6()
        .pb_12()
        .text_center()
}

async fn focus_on(event: FocusHandle) {
    control::focus(&event);
}

struct AppNav {
    key: Key,
    active: Signal<String>,
    is_back: bool,
    on_settings: EventHandler<()>,
}

component!(AppNav);

impl AppNav {
    #[track_caller]
    pub fn new(active: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            active,
            is_back: false,
            on_settings: Callback::new(|_| {}),
        }
    }

    pub fn is_back(mut self, is_back: bool) -> Self {
        self.is_back = is_back;
        self
    }

    pub fn on_settings(mut self, on_settings: impl Fn(()) + 'static) -> Self {
        self.on_settings = Callback::new(on_settings);
        self
    }
}

impl RenderOnce for AppNav {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            active,
            is_back,
            on_settings,
            ..
        } = self;

        let row = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
        div()
            .look(from_left_look())
            .child(SidebarHeader::new().child(BrandRow::new().name("Halden")))
            .child(
                SidebarContent::new().child(
                    SidebarGroup::new().child(
                        SidebarMenu::new().children(
                            pages_of(&MAIN)
                                .into_iter()
                                .map(|page| PageButton::new(page, active).key(page.id)),
                        ),
                    ),
                ),
            )
            .child(
                SidebarFooter::new().child(
                    html::button()
                        .look(row)
                        .on_click(move |_| on_settings.call(()))
                        .on_mounted(move |event: FocusHandle| {
                            if is_back {
                                spawn(focus_on(event));
                            }
                        })
                        .child(SettingsIcon::new())
                        .child(
                            div()
                                .look(Look::new().min_w_0().flex_1().truncate())
                                .child("Settings"),
                        )
                        .child(ChevronRightIcon::new().look(Look::new().size_3p5())),
                ),
            )
    }
}

struct SettingsNav {
    key: Key,
    chosen: Signal<&'static str>,
    on_back: EventHandler<()>,
}

component!(SettingsNav);

impl SettingsNav {
    #[track_caller]
    pub fn new(chosen: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            chosen,
            on_back: Callback::new(|_| {}),
        }
    }

    pub fn on_back(mut self, on_back: impl Fn(()) + 'static) -> Self {
        self.on_back = Callback::new(on_back);
        self
    }
}

impl RenderOnce for SettingsNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            chosen, on_back, ..
        } = self;

        let chosen = chosen;
        let query = use_signal(window, cx, String::new);
        let row = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
        let is_missing = !has_match(&query.read());
        div()
            .look(from_right_look())
            .child(
                SidebarHeader::new()
                    .child(
                        html::button()
                            .look(row)
                            .on_click(move |_| on_back.call(()))
                            .on_mounted(move |event: FocusHandle| {
                                spawn(focus_on(event));
                            })
                            .child(ArrowLeftIcon::new())
                            .child("Back to Halden"),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(SearchIcon::new().look(filter_look()))
                            .child(
                                Input::new()
                                    .look(Look::new().pl_7())
                                    .aria_label("Find a setting")
                                    .placeholder("Find a setting")
                                    .value(query())
                                    .on_value_change({
                                        let query = query.clone();
                                        move |text: String| query.set(text)
                                    }),
                            ),
                    ),
            )
            .child(
                SidebarContent::new()
                    .when(is_missing, |parent| {
                        parent.child(
                            div()
                                .look(no_setting_look())
                                .child("No setting has that name"),
                        )
                    })
                    .children(SETTING_GROUPS.iter().filter_map(|group| {
                        (!settings_matching(group, &query.read()).is_empty()).then(|| {
                            SidebarGroup::new()
                                .key(group.label)
                                .look(Look::new().py_1())
                                .child(SidebarGroupLabel::new().child(group.label))
                                .child(SidebarMenu::new().children(
                                    settings_matching(group, &query.read()).into_iter().map(
                                        |setting| {
                                            SidebarMenuItem::new().key(setting.id).child(
                                                SidebarMenuButton::new()
                                                    .is_active(chosen() == setting.id)
                                                    .on_click({
                                                        let chosen = chosen.clone();
                                                        let setting = setting;
                                                        move |_| chosen.set(setting.id)
                                                    })
                                                    .child(glyph(setting.icon))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate(),
                                                            )
                                                            .child(setting.label),
                                                    ),
                                            )
                                        },
                                    ),
                                ))
                        })
                    })),
            )
    }
}

struct SettingPane {
    key: Key,
    setting: &'static Setting,
}

roots!(SettingPane);

impl SettingPane {
    #[track_caller]
    pub fn new(setting: &'static Setting) -> Self {
        Self {
            key: Key::here(),
            setting,
        }
    }
}

impl RenderRoots for SettingPane {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { setting, .. } = self;

        Roots::new()
            .child(PageBar::new().title(setting.label))
            .child(
                div()
                    .look(pane_look())
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(glyph(setting.icon)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(setting.hint),
                    ),
            )
    }
}

pub struct Sidebar12 {
    key: Key,
}

component!(Sidebar12);
ndekoui_gpui::default_new!(Sidebar12);

#[allow(dead_code)]
impl Sidebar12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "tasks".to_string());
        let chosen = use_signal(window, cx, || "profile");
        let is_in_settings = use_signal(window, cx, || false);
        let has_been = use_signal(window, cx, || false);
        let open_settings = {
            let has_been = has_been.clone();
            let is_in_settings = is_in_settings.clone();
            move |()| {
                is_in_settings.set(true);
                has_been.set(true);
            }
        };
        let leave_settings = {
            let is_in_settings = is_in_settings.clone();
            move |()| is_in_settings.set(false)
        };
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(Sidebar::new().label("Halden navigation").map(|parent| {
                    if is_in_settings() {
                        return parent.child(SettingsNav::new(chosen).on_back(leave_settings));
                    }
                    parent.child(
                        AppNav::new(active)
                            .is_back(has_been())
                            .on_settings(open_settings),
                    )
                }))
                .child(SidebarInset::new().map(|parent| {
                    if is_in_settings() {
                        return parent
                            .children(SettingPane::new(setting_of(chosen())).roots(window, cx));
                    }
                    parent.children(PageView::new(page_of(&active())).roots(window, cx))
                })),
        )
    }
}
