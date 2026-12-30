use dioxus::prelude::*;

use super::content::{NavGroup, NavItem, docs_path_of, shown_groups, shown_items_of};
use crate::components::ui::scroll_area::ScrollArea;
use crate::components::ui::select_native::SelectNative;

const NAVIGATION_ID: &str = "docs-navigation";

const LINK: &str = "text-muted-foreground hover:text-foreground aria-[current=page]:bg-foreground/[0.06] aria-[current=page]:text-foreground aria-[current=page]:font-medium focus-visible:ring-ring/25 flex h-8 w-fit items-center rounded-full px-3 text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

const NEW_MARK: &str = "bg-success/10 text-success-foreground ml-2 rounded-full px-1.5 text-[11px] font-medium whitespace-nowrap";

const UPDATED_MARK: &str = "bg-warning/10 text-warning-foreground ml-2 rounded-full px-1.5 text-[11px] font-medium whitespace-nowrap";

const KEEP_PLACE: &str = r#"
const navigationId = await dioxus.recv();
const navigation = document.getElementById(navigationId);
const rail = navigation?.closest("[data-slot='scroll-area-viewport']");

const storedPlace = () => {
  try {
    return window.sessionStorage.getItem(navigationId);
  } catch {
    return null;
  }
};
const returnToLastPlace = () => {
  const stored = storedPlace();
  if (stored !== null) {
    rail.scrollTop = Number(stored);
  }
};
const keepPlace = () => {
  const place = Math.round(rail.scrollTop);
  try {
    window.sessionStorage.setItem(navigationId, String(place));
  } catch {
    return;
  }
};

if (rail) {
  returnToLastPlace();
  const link = navigation.querySelector("[aria-current]");
  link?.scrollIntoView({ block: "nearest" });
  navigation.addEventListener("click", keepPlace);
}
"#;

const OPEN_PAGE: &str = r"
const href = await dioxus.recv();
window.location.assign(href);
";

fn item_view(item: &'static NavItem, slug: &str) -> Element {
    let href = docs_path_of(item.slug);
    let is_open = item.slug == slug;
    let current_mark = is_open.then_some("page");
    rsx! {
        li {
            a { class: LINK, href, "aria-current": current_mark,
                span { "{item.name}" }
                if item.is_new {
                    span { class: NEW_MARK, "New" }
                }
                if item.is_updated {
                    span { class: UPDATED_MARK, "Updated" }
                }
            }
        }
    }
}

fn group_view(group: &'static NavGroup, slug: &str) -> Element {
    let items = shown_items_of(group).into_iter();
    let items = items.map(|item| item_view(item, slug));
    rsx! {
        li {
            div { class: "text-foreground px-3 pb-2 text-[13px] font-medium", "{group.name}" }
            ul { role: "list", class: "space-y-0.5", {items} }
        }
    }
}

// NOTE: a link reloads the page, so the place of the rail is kept for the next page.
#[component]
pub fn NavigationDesktop(slug: &'static str) -> Element {
    use_effect(move || {
        let script = document::eval(KEEP_PLACE);
        let _ = script.send(NAVIGATION_ID);
    });
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| group_view(group, slug));
    rsx! {
        aside { class: "sticky top-16 -ms-3 hidden h-[calc(100dvh-4rem)] w-[232px] shrink-0 pt-8 md:block lg:pt-12",
            ScrollArea { class: "h-full w-full",
                nav { id: NAVIGATION_ID, "aria-label": "Docs pages",
                    ul {
                        role: "list",
                        class: "h-full pb-9 [&>li:not(:first-child)>div]:pt-6",
                        {groups}
                    }
                }
            }
        }
    }
}

fn option_view(item: &'static NavItem, slug: &str) -> Element {
    let href = docs_path_of(item.slug);
    let is_open = item.slug == slug;
    rsx! {
        option { value: "{href}", selected: is_open, "{item.name}" }
    }
}

fn option_group_view(group: &'static NavGroup, slug: &str) -> Element {
    let items = shown_items_of(group).into_iter();
    let options = items.map(|item| option_view(item, slug));
    rsx! {
        optgroup { label: group.name, {options} }
    }
}

fn open_page(event: Event<FormData>) {
    let navigation = document::eval(OPEN_PAGE);
    let _ = navigation.send(event.value());
}

#[component]
pub fn NavigationMobile(slug: &'static str) -> Element {
    let groups = shown_groups().into_iter();
    let groups = groups.map(|group| option_group_view(group, slug));
    rsx! {
        div { class: "block w-full pt-8 md:hidden",
            SelectNative {
                aria_label: "Docs pages",
                onchange: open_page,
                class: "h-10 w-full rounded-full ps-4 text-sm font-medium",
                {groups}
            }
        }
    }
}
