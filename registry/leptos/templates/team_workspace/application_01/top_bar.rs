use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{IconProps, LayoutIcon, MenuIcon};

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

/// The first faces of the team, then how many more there are.
#[component]
fn AvatarStack(people: &'static [Person]) -> impl IntoView {
    let shown_count = people.len().min(STACK_LIMIT);
    let shown = &people[..shown_count];
    let hidden_count = people.len() - shown.len();
    let has_hidden = hidden_count > 0;
    let avatars = shown
        .iter()
        .map(|person| view! { <PersonAvatar person=*person class=STACKED_AVATAR /> });
    let avatars = avatars.collect_view();
    let hidden_text = format!("+{hidden_count}");
    let hidden_badge = has_hidden.then(|| view! { <span class=HIDDEN_COUNT>{hidden_text}</span> });
    view! {
        <div role="group" aria-label="Team members" class="hidden items-center sm:flex">
            {avatars}
            {hidden_badge}
        </div>
    }
}

/// The bar above every page: the way to the sidebar, where the page sits, the team and
/// what the page passes in (the inbox bell).
#[component]
pub fn TopBar(
    #[prop(into)] page: Signal<&'static NavItem>,
    #[prop(into)] ancestor: Signal<Option<&'static str>>,
    people: &'static [Person],
    #[prop(into)] is_sidebar_hidden: Signal<bool>,
    on_show_sidebar: Callback<()>,
    on_open_navigation: Callback<()>,
    children: Children,
) -> impl IntoView {
    let page_icon = move || {
        let current = page.get();
        let props = IconProps::builder().class(PAGE_ICON).build();
        (current.icon)(props)
    };
    let page_label = move || page.get().label;
    let ancestor_crumb = move || {
        let current = ancestor.get();
        current.map(|name| {
            view! {
                <BreadcrumbItem class="hidden sm:inline-flex">{name}</BreadcrumbItem>
                <BreadcrumbSeparator class="hidden sm:block" />
            }
        })
    };
    let open_navigation = move |_: MouseEvent| on_open_navigation.run(());
    let show_sidebar = move |_: MouseEvent| on_show_sidebar.run(());
    view! {
        <header class="hairline-b border-border flex h-11 shrink-0 items-center gap-2 px-3 md:px-4">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Open navigation"
                on_click=open_navigation
                class="text-muted-foreground md:hidden"
            >
                <MenuIcon />
            </Button>
            <Show when=move || is_sidebar_hidden.get()>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Show sidebar"
                    on_click=show_sidebar
                    class="text-muted-foreground hidden md:inline-flex"
                >
                    <LayoutIcon />
                </Button>
            </Show>
            <Breadcrumb attr:class="min-w-0">
                <BreadcrumbList class="flex-nowrap">
                    <li aria-hidden="true" class="flex">
                        {page_icon}
                    </li>
                    {ancestor_crumb}
                    <BreadcrumbItem class="min-w-0">
                        <BreadcrumbPage class="truncate">{page_label}</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <div class="ml-auto flex items-center gap-2">
                <AvatarStack people=people />
                {children()}
            </div>
        </header>
    }
}
