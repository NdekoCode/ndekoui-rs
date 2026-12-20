use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{ScrollContainer, scroll_script, use_page_script};

const STEP_CLASS: &str = "group/step flex min-h-[70svh] flex-col justify-center gap-4 py-10";

const PANEL_CLASS: &str = "sticky top-0 hidden h-svh items-center self-start @xl:flex";

/// Tells which step crosses the middle of the scrolling area: a one percent
/// band across it.
const WATCH_STEPS: &str = r#"
const stepCount = __COUNT__;
for (let index = 0; index < stepCount; index += 1) {
  const view = { root: container, margin: '-50% 0px -49% 0px' };
  watchView(element.children[index], view, (isCrossing) => {
    if (isCrossing) {
      dioxus.send(index);
    }
  });
}
"#;

/// One step: its text, and the picture the panel shows while it is active.
#[derive(Clone, PartialEq)]
pub struct StickyScrollStep {
    pub title: Element,
    pub description: Element,
    pub media: Element,
}

/// The side of the panel on a wide screen.
#[allow(dead_code, reason = "an app puts its panel on one side or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StickyScrollSide {
    Start,
    #[default]
    End,
}

impl StickyScrollSide {
    fn panel_order(self) -> &'static str {
        match self {
            Self::Start => "@xl:order-first",
            Self::End => "",
        }
    }
}

fn state_of(is_active: bool) -> &'static str {
    if is_active {
        return "active";
    }
    "inactive"
}

/// Steps that scroll past a panel that stays: the panel shows the picture
/// of the step in the middle of the scrolling area. On a narrow screen each
/// step carries its own picture.
#[component]
pub fn StickyScroll(
    /// The steps, in order.
    steps: Vec<StickyScrollStep>,
    /// The scrolling area the steps go through, instead of the window.
    container_ref: Option<ScrollContainer>,
    /// The side of the panel on a wide screen.
    #[props(default)]
    media_side: StickyScrollSide,
    #[props(into)] class: Option<String>,
    /// The class of the panel that stays, which takes its height.
    #[props(into)]
    frame_class: Option<String>,
    /// The class of each step.
    #[props(into)]
    step_class: Option<String>,
) -> Element {
    let mut active_index = use_signal(|| 0_usize);
    let shown_index = active_index();
    let step_count = steps.len().to_string();
    let body = WATCH_STEPS.replace("__COUNT__", &step_count);
    let source = scroll_script(container_ref, &body);
    let list = use_page_script(&source, move |index: usize| active_index.set(index));
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["@container", &caller_class]);
    let caller_frame_class = frame_class.unwrap_or_default();
    let panel_class = cn(&[PANEL_CLASS, media_side.panel_order(), &caller_frame_class]);
    let caller_step_class = step_class.unwrap_or_default();
    let row_class = cn(&[STEP_CLASS, &caller_step_class]);

    // In the panel, the outgoing picture stays opaque under the incoming one
    // until its fade ends, so the panel never shows the page through a
    // half-faded pair.
    rsx! {
        div { class: root_class,
            div { class: "grid gap-x-12 @xl:grid-cols-2",
                ol {
                    "data-ndekoui-script": list.mark(),
                    onmounted: move |event| list.on_mounted(event),
                    class: "flex flex-col",
                    for (index , step) in steps.iter().enumerate() {
                        li {
                            key: "{index}",
                            "data-step-index": "{index}",
                            "data-state": state_of(index == shown_index),
                            class: "{row_class}",
                            div { class: "@xl:hidden", {step.media.clone()} }
                            div { class: "flex flex-col gap-2",
                                h3 { class: "text-muted-foreground group-data-[state=active]/step:text-foreground text-lg font-semibold text-balance transition-colors duration-200",
                                    {step.title.clone()}
                                }
                                div { class: "text-muted-foreground text-sm", {step.description.clone()} }
                            }
                        }
                    }
                }
                div { "aria-hidden": "true", class: panel_class,
                    div { class: "grid w-full",
                        for (index , step) in steps.iter().enumerate() {
                            div {
                                key: "{index}",
                                "data-state": state_of(index == shown_index),
                                class: "col-start-1 row-start-1 opacity-0 transition-opacity delay-200 duration-0 data-[state=active]:z-10 data-[state=active]:opacity-100 data-[state=active]:delay-0 data-[state=active]:duration-200 data-[state=active]:ease-(--ease-out-strong)",
                                {step.media.clone()}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A pile of sections: each one stays at the top while the next covers it.
#[component]
pub fn StickySections(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);

    rsx! {
        div { class: root_class, ..attributes, {children} }
    }
}

/// One section of the pile, as tall as the screen unless its class says
/// otherwise.
#[component]
pub fn StickySection(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["sticky top-0 flex h-svh flex-col", &caller_class]);

    rsx! {
        section { class: root_class, ..attributes, {children} }
    }
}
