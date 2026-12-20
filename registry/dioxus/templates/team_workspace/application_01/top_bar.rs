use dioxus::prelude::*;
use ndekoui_dioxus::icons::{IconProps, LayoutIcon, MenuIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{NavItem, Person};
use super::task_glyphs::PersonAvatar;

const STACK_LIMIT: usize = 4;

const STACKED_AVATAR: &str = "ring-background -ml-1.5 size-6 text-[10px] ring-2 first:ml-0";

const HIDDEN_COUNT: &str = "bg-muted text-muted-foreground ring-background -ml-1.5 inline-flex size-6 items-center justify-center rounded-full text-[10px] font-medium tabular-nums ring-2";

const PAGE_ICON: &str = "text-muted-foreground size-4 shrink-0";

fn page_icon_of(page: &NavItem) -> Element {
    let props = IconProps {
        class: Some(PAGE_ICON.to_string()),
        ..IconProps::default()
    };
    (page.icon)(props)
}

/// The first faces of the team, then how many more there are.
#[component]
fn AvatarStack(people: &'static [Person]) -> Element {
    let shown_count = people.len().min(STACK_LIMIT);
    let shown = &people[..shown_count];
    let hidden_count = people.len() - shown.len();
    let has_hidden = hidden_count > 0;
    rsx! {
        div {
            role: "group",
            aria_label: "Team members",
            class: "hidden items-center sm:flex",
            for person in shown.iter() {
                PersonAvatar {
                    key: "{person.id}",
                    person: *person,
                    class: STACKED_AVATAR,
                }
            }
            if has_hidden {
                span { class: HIDDEN_COUNT, "+{hidden_count}" }
            }
        }
    }
}

/// The bar above every page: the way to the sidebar, where the page sits, the team and
/// what the page passes in (the inbox bell).
#[component]
pub fn TopBar(
    page: &'static NavItem,
    ancestor: Option<&'static str>,
    people: &'static [Person],
    is_sidebar_hidden: bool,
    on_show_sidebar: EventHandler<()>,
    on_open_navigation: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        header { class: "hairline-b border-border flex h-11 shrink-0 items-center gap-2 px-3 md:px-4",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Open navigation",
                onclick: move |_| on_open_navigation.call(()),
                class: "text-muted-foreground md:hidden",
                MenuIcon {}
            }
            if is_sidebar_hidden {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Show sidebar",
                    onclick: move |_| on_show_sidebar.call(()),
                    class: "text-muted-foreground hidden md:inline-flex",
                    LayoutIcon {}
                }
            }
            Breadcrumb { class: "min-w-0",
                BreadcrumbList { class: "flex-nowrap",
                    li { "aria-hidden": "true", class: "flex", {page_icon_of(page)} }
                    if let Some(name) = ancestor {
                        BreadcrumbItem { class: "hidden sm:inline-flex", "{name}" }
                        BreadcrumbSeparator { class: "hidden sm:block" }
                    }
                    BreadcrumbItem { class: "min-w-0",
                        BreadcrumbPage { class: "truncate", "{page.label}" }
                    }
                }
            }
            div { class: "ml-auto flex items-center gap-2",
                AvatarStack { people }
                {children}
            }
        }
    }
}
