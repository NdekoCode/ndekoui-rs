//! The choice between Leptos and Dioxus. The site has the same pages in both:
//! its bar holds the switch, which stores the choice and draws the page again
//! in the other framework (`gallery/shared/framework.js`). A code panel uses
//! the same tabs to show an item's code in either, without leaving the page.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::frameworks::{FRAMEWORKS, Framework, framework_named};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

/// The framework that draws this build of the site.
pub const DRAWN_WITH: Framework = Framework::Leptos;

const STORAGE_KEY: &str = "framework";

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
pub fn FrameworkMark(framework: Framework) -> impl IntoView {
    view! { <img src=framework.mark() alt="" width="16" height="16" class="size-4 shrink-0" /> }
}

/// One tab for each framework.
#[component]
pub fn FrameworkTabs(
    #[prop(into)] chosen: Signal<Framework>,
    #[prop(into)] on_choose: Callback<Framework>,
    /// What the tabs are called for screen readers.
    label: &'static str,
    /// The classes of the names beside the marks.
    #[prop(optional)]
    name_class: &'static str,
    /// The classes of a tab.
    #[prop(optional)]
    tab_class: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let value = Signal::derive(move || chosen.get().slug().to_string());
    let choose = move |slug: String| {
        let Some(framework) = framework_named(&slug) else {
            return;
        };
        on_choose.run(framework);
    };
    let tab_of = move |framework: Framework| {
        view! {
            <TabsTab value=framework.slug() class=tab_class>
                <FrameworkMark framework />
                <span class=name_class>{framework.title()}</span>
            </TabsTab>
        }
    };
    view! {
        <Tabs value=value on_value_change=choose class=class>
            <TabsList variant=TabsListVariant::Segmented attr:aria-label=label>
                {FRAMEWORKS.into_iter().map(tab_of).collect_view()}
            </TabsList>
        </Tabs>
    }
}

/// Keeps the choice for every page, then draws this one again.
fn draw_site_with(framework: Framework) {
    if framework == DRAWN_WITH {
        return;
    }
    let storage = window().local_storage().ok().flatten();
    if let Some(storage) = storage {
        let _ = storage.set_item(STORAGE_KEY, framework.slug());
    }
    let _ = window().location().reload();
}

/// Chooses the framework the whole site is drawn with.
#[component]
pub fn FrameworkSwitch(
    /// Shows the marks alone at any width.
    #[prop(optional)]
    is_compact: bool,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let chosen = RwSignal::new(DRAWN_WITH);
    let choose = move |framework: Framework| {
        chosen.set(framework);
        draw_site_with(framework);
    };
    view! {
        <FrameworkTabs
            chosen
            on_choose=choose
            label="Framework of the site"
            name_class=name_class_of(is_compact)
            tab_class=COMPACT_TAB
            class
        />
    }
}

/// The line that says an item, or a list of them, exists in both frameworks.
#[component]
pub fn FrameworkSupport(#[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&[
        "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
        class,
    ]);
    let name_of = |framework: Framework| {
        view! {
            <span class="flex items-center gap-1.5">
                <FrameworkMark framework />
                {framework.title()}
            </span>
        }
    };
    view! {
        <p class=classes>
            {name_of(Framework::Leptos)} <span>"and"</span> {name_of(Framework::Dioxus)}
        </p>
    }
}
