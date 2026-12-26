use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::frameworks::{FRAMEWORKS, Framework, framework_named};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

pub const DRAWN_WITH: Framework = Framework::Leptos;

const STORAGE_KEY: &str = "framework";

const COMPACT_TAB: &str = "group-data-[variant=segmented]/tabs-list:px-2 xl:group-data-[variant=segmented]/tabs-list:px-2.5";

fn name_class_of(is_compact: bool) -> &'static str {
    if is_compact {
        return "sr-only";
    }
    "max-xl:sr-only"
}

#[component]
pub fn FrameworkMark(framework: Framework) -> impl IntoView {
    view! { <img src=framework.mark() alt="" width="16" height="16" class="size-4 shrink-0" /> }
}

#[component]
pub fn FrameworkTabs(
    #[prop(into)] chosen: Signal<Framework>,
    #[prop(into)] on_choose: Callback<Framework>,
    label: &'static str,
    #[prop(optional)] name_class: &'static str,
    #[prop(optional)] tab_class: &'static str,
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

#[component]
pub fn FrameworkSwitch(
    #[prop(optional)] is_compact: bool,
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
