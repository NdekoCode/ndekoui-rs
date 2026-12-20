//! The choice between Leptos and Dioxus. The site has the same pages in both:
//! its bar holds the switch, which stores the choice and draws the page again
//! in the other framework (`gallery/shared/framework.js`). A code panel uses
//! the same tabs to show an item's code in either, without leaving the page.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::frameworks::{FRAMEWORKS, Framework, framework_named};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

/// The framework that draws this build of the site.
pub const DRAWN_WITH: Framework = Framework::Dioxus;

/// Keeps the framework it receives for every page, then draws this one again.
const DRAW_SITE_WITH: &str = r#"
const framework = await dioxus.recv();
try {
  window.localStorage.setItem("framework", framework);
} catch (error) {
  // The browser refuses to store it, so the choice cannot be kept.
}
window.location.reload();
"#;

/// Where there is little room, a tab shows its mark alone.
const COMPACT_TAB: &str = "group-data-[variant=segmented]/tabs-list:px-2 xl:group-data-[variant=segmented]/tabs-list:px-2.5";

fn name_class_of(is_compact: bool) -> &'static str {
    if is_compact {
        return "sr-only";
    }
    "max-xl:sr-only"
}

/// The mark of a framework. Its name is always written beside it.
#[component]
pub fn FrameworkMark(framework: Framework) -> Element {
    rsx! {
        img {
            src: framework.mark(),
            alt: "",
            width: "16",
            height: "16",
            class: "size-4 shrink-0",
        }
    }
}

/// One tab for each framework.
#[component]
pub fn FrameworkTabs(
    chosen: Framework,
    on_choose: EventHandler<Framework>,
    /// What the tabs are called for screen readers.
    label: &'static str,
    /// The classes of the names beside the marks.
    #[props(default)]
    name_class: &'static str,
    /// The classes of a tab.
    #[props(default)]
    tab_class: &'static str,
    #[props(default)] class: &'static str,
) -> Element {
    let choose = move |slug: String| {
        let Some(framework) = framework_named(&slug) else {
            return;
        };
        on_choose.call(framework);
    };
    rsx! {
        Tabs { value: chosen.slug(), on_value_change: choose, class,
            TabsList { variant: TabsListVariant::Segmented, aria_label: label,
                for framework in FRAMEWORKS {
                    TabsTab { key: "{framework.slug()}", value: framework.slug(), class: tab_class,
                        FrameworkMark { framework }
                        span { class: name_class, {framework.title()} }
                    }
                }
            }
        }
    }
}

fn draw_site_with(framework: Framework) {
    if framework == DRAWN_WITH {
        return;
    }
    let script = document::eval(DRAW_SITE_WITH);
    let _ = script.send(framework.slug());
}

/// Chooses the framework the whole site is drawn with.
#[component]
pub fn FrameworkSwitch(
    /// Shows the marks alone at any width.
    #[props(default)]
    is_compact: bool,
    #[props(default)] class: &'static str,
) -> Element {
    let mut chosen = use_signal(|| DRAWN_WITH);
    let choose = move |framework: Framework| {
        chosen.set(framework);
        draw_site_with(framework);
    };
    rsx! {
        FrameworkTabs {
            chosen: chosen(),
            on_choose: choose,
            label: "Framework of the site",
            name_class: name_class_of(is_compact),
            tab_class: COMPACT_TAB,
            class,
        }
    }
}

/// The line that says an item, or a list of them, exists in both frameworks.
#[component]
pub fn FrameworkSupport(#[props(default)] class: &'static str) -> Element {
    let classes = cn(&[
        "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
        class,
    ]);
    let name_of = |framework: Framework| {
        rsx! {
            span { class: "flex items-center gap-1.5",
                FrameworkMark { framework }
                {framework.title()}
            }
        }
    };
    rsx! {
        p { class: "{classes}",
            {name_of(Framework::Leptos)}
            span { "and" }
            {name_of(Framework::Dioxus)}
        }
    }
}
