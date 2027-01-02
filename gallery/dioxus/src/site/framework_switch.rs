use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::framework_choice::{store_choice, stored_choice};
use super::frameworks::{FRAMEWORKS, Framework, framework_named};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

pub const DRAWN_WITH: Framework = Framework::Dioxus;

const DRAW_SITE_WITH: &str = r#"
const framework = await dioxus.recv();
try {
  window.localStorage.setItem("framework", framework);
} catch (error) {
  // The browser refuses to store it, so the choice cannot be kept.
}
window.location.reload();
"#;

const COMPACT_TAB: &str = "group-data-[variant=segmented]/tabs-list:px-1.5 lg:group-data-[variant=segmented]/tabs-list:px-2";

pub fn use_chosen_framework_provider() {
    use_context_provider(|| Signal::new(stored_choice(DRAWN_WITH)));
}

pub fn use_chosen_framework() -> Signal<Framework> {
    use_context::<Signal<Framework>>()
}

fn name_class_of(is_compact: bool) -> &'static str {
    if is_compact {
        return "sr-only";
    }
    "max-xl:sr-only"
}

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

#[component]
pub fn FrameworkTabs(
    chosen: Framework,
    on_choose: EventHandler<Framework>,
    label: &'static str,
    #[props(default)] name_class: &'static str,
    #[props(default)] tab_class: &'static str,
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
    let is_drawn = framework == DRAWN_WITH;
    let draws_pages = framework != Framework::Gpui;
    let needs_reload = draws_pages && !is_drawn;
    if !needs_reload {
        return;
    }
    let script = document::eval(DRAW_SITE_WITH);
    let _ = script.send(framework.slug());
}

#[component]
pub fn FrameworkSwitch(
    #[props(default)] is_compact: bool,
    #[props(default)] class: &'static str,
) -> Element {
    let mut chosen = use_chosen_framework();
    let choose = move |framework: Framework| {
        store_choice(framework);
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

#[component]
pub fn FrameworkSupport(#[props(default)] class: &'static str) -> Element {
    let classes = cn(&[
        "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
        class,
    ]);
    let name_of = |framework: Framework, comma: &'static str| {
        rsx! {
            span { class: "flex items-center gap-1.5",
                FrameworkMark { framework }
                span {
                    {framework.title()}
                    {comma}
                }
            }
        }
    };
    rsx! {
        p { class: "{classes}",
            {name_of(Framework::Leptos, ",")}
            {name_of(Framework::Dioxus, "")}
            span { "and" }
            {name_of(Framework::Gpui, "")}
        }
    }
}
