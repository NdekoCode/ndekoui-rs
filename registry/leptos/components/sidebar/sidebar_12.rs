use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ArrowLeftIcon, BellIcon, ChevronRightIcon, CreditCardIcon, Icon, KeyIcon, PaletteIcon,
    SearchIcon, SettingsIcon, UserIcon, UsersIcon, WebhookIcon,
};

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

const FROM_RIGHT: &str = "flex min-h-0 flex-1 flex-col transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-x-4 starting:opacity-0 motion-reduce:transition-none";

const FROM_LEFT: &str = "flex min-h-0 flex-1 flex-col transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-x-4 starting:opacity-0 motion-reduce:transition-none";

const FILTER: &str =
    "text-muted-foreground pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2";

const NO_SETTING: &str = "text-muted-foreground px-4 py-6 text-center text-[13px]";

const PANE: &str = "flex flex-1 flex-col items-center justify-center gap-2 px-6 pb-12 text-center";

fn focus_when_shown(target: NodeRef<leptos::html::Button>, is_wanted: bool) {
    Effect::new(move |_| {
        let Some(button) = target.get() else {
            return;
        };
        if is_wanted {
            let _ = button.focus();
        }
    });
}

#[component]
fn AppNav(active: RwSignal<String>, is_back: bool, on_settings: Callback<()>) -> impl IntoView {
    let row = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
    let settings_button = NodeRef::<leptos::html::Button>::new();
    focus_when_shown(settings_button, is_back);
    let buttons = pages_of(&MAIN)
        .into_iter()
        .map(move |page| view! { <PageButton page=page active=active /> });
    view! {
        <div class=FROM_LEFT>
            <SidebarHeader>
                <BrandRow name="Halden" />
            </SidebarHeader>
            <SidebarContent>
                <SidebarGroup>
                    <SidebarMenu>{buttons.collect_view()}</SidebarMenu>
                </SidebarGroup>
            </SidebarContent>
            <SidebarFooter>
                <button
                    type="button"
                    node_ref=settings_button
                    class=row
                    on:click=move |_| on_settings.run(())
                >
                    <SettingsIcon />
                    <span class="min-w-0 flex-1 truncate">"Settings"</span>
                    <ChevronRightIcon class="size-3.5" />
                </button>
            </SidebarFooter>
        </div>
    }
}

#[component]
fn SettingRows(
    group: &'static SettingGroup,
    query: RwSignal<String>,
    chosen: RwSignal<&'static str>,
) -> impl IntoView {
    let shown = move || query.with(|query| settings_matching(group, query));
    let has_rows = move || !shown().is_empty();
    view! {
        <Show when=has_rows>
            <SidebarGroup class="py-1">
                <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
                <SidebarMenu>
                    <For each=shown key=|setting| setting.id let:setting>
                        <SidebarMenuItem>
                            <SidebarMenuButton
                                is_active=Signal::derive(move || chosen.get() == setting.id)
                                on_click=move |_: ev::MouseEvent| chosen.set(setting.id)
                            >
                                {glyph(setting.icon)}
                                <span class="min-w-0 flex-1 truncate">{setting.label}</span>
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    </For>
                </SidebarMenu>
            </SidebarGroup>
        </Show>
    }
}

#[component]
fn SettingsNav(chosen: RwSignal<&'static str>, on_back: Callback<()>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let row = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
    let back_button = NodeRef::<leptos::html::Button>::new();
    focus_when_shown(back_button, true);
    let is_missing = move || query.with(|query| !has_match(query));
    let groups = SETTING_GROUPS
        .iter()
        .map(move |group| view! { <SettingRows group=group query=query chosen=chosen /> });
    view! {
        <div class=FROM_RIGHT>
            <SidebarHeader>
                <button
                    type="button"
                    node_ref=back_button
                    class=row
                    on:click=move |_| on_back.run(())
                >
                    <ArrowLeftIcon />
                    "Back to Halden"
                </button>
                <div class="relative">
                    <SearchIcon class=FILTER />
                    <Input
                        class="pl-7"
                        attr:aria-label="Find a setting"
                        attr:placeholder="Find a setting"
                        value=query
                        on_value_change=move |text: String| query.set(text)
                    />
                </div>
            </SidebarHeader>
            <SidebarContent>
                <Show when=is_missing>
                    <p class=NO_SETTING>"No setting has that name"</p>
                </Show>
                {groups.collect_view()}
            </SidebarContent>
        </div>
    }
}

#[component]
fn SettingPane(setting: &'static Setting) -> impl IntoView {
    view! {
        <PageBar title=setting.label />
        <div class=PANE>
            <span class="text-muted-foreground">{glyph(setting.icon)}</span>
            <p class="text-[13px] font-medium">{setting.hint}</p>
        </div>
    }
}

#[component]
pub fn Sidebar12() -> impl IntoView {
    let active = RwSignal::new("tasks".to_string());
    let chosen = RwSignal::new("profile");
    let is_in_settings = RwSignal::new(false);
    let has_been = RwSignal::new(false);
    let open_settings = Callback::new(move |()| {
        is_in_settings.set(true);
        has_been.set(true);
    });
    let leave_settings = Callback::new(move |()| is_in_settings.set(false));
    let page = Signal::derive(move || page_of(&active.get()));
    let app_nav = move || {
        let is_back = has_been.get_untracked();
        view! { <AppNav active=active is_back=is_back on_settings=open_settings /> }
    };
    let app_page = move || view! { <PageView page=page /> };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Halden navigation">
                    <Show when=move || is_in_settings.get() fallback=app_nav>
                        <SettingsNav chosen=chosen on_back=leave_settings />
                    </Show>
                </Sidebar>
                <SidebarInset>
                    <Show when=move || is_in_settings.get() fallback=app_page>
                        {move || view! { <SettingPane setting=setting_of(chosen.get()) /> }}
                    </Show>
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
