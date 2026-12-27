use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    Building2Icon, GlobeIcon, HistoryIcon, KeyIcon, LaptopIcon, LockIcon, LogInIcon, LogOutIcon,
    UserIcon, UserShieldIcon, UsersIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::console::Console;
use super::data::{NAV_GROUPS, NavGroup, ORGANISATION_NAME, Section};
use super::parts::BrandLine;

const LINK: &str = "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const LINK_CURRENT: &str = "bg-foreground/[0.07] text-foreground focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const GLYPH: &str = "size-4 shrink-0";

fn icon_of(section: Section) -> AnyView {
    match section {
        Section::Profile => view! { <UserIcon class=GLYPH /> }.into_any(),
        Section::Security => view! { <LockIcon class=GLYPH /> }.into_any(),
        Section::Sessions => view! { <LaptopIcon class=GLYPH /> }.into_any(),
        Section::Members => view! { <UsersIcon class=GLYPH /> }.into_any(),
        Section::Roles => view! { <UserShieldIcon class=GLYPH /> }.into_any(),
        Section::Domains => view! { <GlobeIcon class=GLYPH /> }.into_any(),
        Section::SingleSignOn => view! { <LogInIcon class=GLYPH /> }.into_any(),
        Section::Keys => view! { <KeyIcon class=GLYPH /> }.into_any(),
        Section::Audit => view! { <HistoryIcon class=GLYPH /> }.into_any(),
    }
}

fn link_class_of(is_current: bool) -> &'static str {
    if is_current {
        return LINK_CURRENT;
    }
    LINK
}

fn current_mark_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

fn section_link(console: Console, section: Section) -> impl IntoView {
    let is_current = Memo::new(move |_| console.section.get() == section);
    view! {
        <button
            type="button"
            aria-current=move || current_mark_of(is_current.get())
            class=move || link_class_of(is_current.get())
            on:click=move |_| console.go_to(section)
        >
            {icon_of(section)}
            {section.label()}
        </button>
    }
}

fn group_view(console: Console, group: &'static NavGroup) -> impl IntoView {
    let links = group
        .sections
        .iter()
        .copied()
        .map(|section| section_link(console, section));
    view! {
        <div class="flex flex-col gap-1">
            <p class="text-muted-foreground px-2.5 pb-1 text-xs">{group.label}</p>
            {links.collect_view()}
        </div>
    }
}

#[component]
pub fn Navigation(console: Console) -> impl IntoView {
    let name = Signal::derive(move || console.profile.get().name);
    let email = move || console.profile.get().email;
    let groups = NAV_GROUPS.iter().map(|group| group_view(console, group));
    view! {
        <div class="flex h-full flex-col gap-6">
            <div class="px-2.5 pt-1">
                <BrandLine name=ORGANISATION_NAME>
                    <Building2Icon class="size-4" />
                </BrandLine>
            </div>
            <nav aria-label="Settings" class="flex flex-1 flex-col gap-5">
                {groups.collect_view()}
            </nav>
            <div class="flex items-center gap-2.5 px-2.5 pb-1">
                <Avatar seed=name />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{move || name.get()}</p>
                    <p class="text-muted-foreground truncate text-xs">{email}</p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Sign out"
                    on_click=move |_: ev::MouseEvent| console.sign_out()
                >
                    <LogOutIcon />
                </Button>
            </div>
        </div>
    }
}
