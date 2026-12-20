use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{ElementNode, InViewOptions, use_in_view_within};

/// A one percent band across the middle of the scrolling area: the step
/// that crosses it is active.
const MIDDLE_BAND: &str = "-50% 0px -49% 0px";

const STEP_CLASS: &str = "group/step flex min-h-[70svh] flex-col justify-center gap-4 py-10";

const PANEL_CLASS: &str = "sticky top-0 hidden h-svh items-center self-start @xl:flex";

/// One step: its text, and the picture the panel shows while it is active.
#[derive(Clone)]
pub struct StickyScrollStep {
    pub title: ViewFn,
    pub description: ViewFn,
    pub media: ViewFn,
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
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
    /// The side of the panel on a wide screen.
    #[prop(optional)]
    media_side: StickyScrollSide,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The class of the panel that stays, which takes its height.
    #[prop(into, optional)]
    frame_class: MaybeProp<String>,
    /// The class of each step.
    #[prop(into, optional)]
    step_class: MaybeProp<String>,
) -> impl IntoView {
    let active_index = RwSignal::new(0_usize);
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["@container", &caller_class])
    };
    let panel_class = move || {
        let caller_class = frame_class.get().unwrap_or_default();
        cn(&[PANEL_CLASS, media_side.panel_order(), &caller_class])
    };
    let media = steps.iter().map(|step| step.media.clone());
    let pictures = media.collect::<Vec<_>>();

    view! {
        <div class=root_class>
            <div class="grid gap-x-12 @xl:grid-cols-2">
                <ol class="flex flex-col">
                    {steps
                        .into_iter()
                        .enumerate()
                        .map(|(index, step)| {
                            view! {
                                <StepRow
                                    step=step
                                    index=index
                                    active_index=active_index
                                    container_ref=container_ref
                                    class=step_class
                                />
                            }
                        })
                        .collect_view()}
                </ol>
                <div aria-hidden="true" class=panel_class>
                    <div class="grid w-full">
                        {pictures
                            .into_iter()
                            .enumerate()
                            .map(|(index, picture)| {
                                let state = move || state_of(active_index.get() == index);
                                // The outgoing picture stays opaque under the
                                // incoming one until its fade ends, so the panel
                                // never shows the page through a half-faded pair.
                                view! {
                                    <div
                                        data-state=state
                                        class="col-start-1 row-start-1 opacity-0 transition-opacity delay-200 duration-0 data-[state=active]:z-10 data-[state=active]:opacity-100 data-[state=active]:delay-0 data-[state=active]:duration-200 data-[state=active]:ease-(--ease-out-strong)"
                                    >
                                        {picture.run()}
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>
        </div>
    }
}

/// One step of the list, which becomes active as it crosses the middle.
#[component]
fn StepRow(
    step: StickyScrollStep,
    index: usize,
    active_index: RwSignal<usize>,
    container_ref: Option<NodeRef<Div>>,
    class: MaybeProp<String>,
) -> impl IntoView {
    let node = ElementNode::new();
    let options = InViewOptions {
        root: container_ref,
        margin: Some(MIDDLE_BAND),
        ..InViewOptions::default()
    };
    let is_crossing = use_in_view_within(node, options);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if is_crossing.get() {
            active_index.set(index);
        }
    });
    let state = move || state_of(active_index.get() == index);
    let row_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[STEP_CLASS, &caller_class])
    };

    view! {
        <li node_ref=node data-step-index=index.to_string() data-state=state class=row_class>
            <div class="@xl:hidden">{step.media.run()}</div>
            <div class="flex flex-col gap-2">
                <h3 class="text-muted-foreground group-data-[state=active]/step:text-foreground text-lg font-semibold text-balance transition-colors duration-200">
                    {step.title.run()}
                </h3>
                <div class="text-muted-foreground text-sm">{step.description.run()}</div>
            </div>
        </li>
    }
}

/// A pile of sections: each one stays at the top while the next covers it.
/// Its other attributes reach the `<div>` through `attr:`.
#[component]
pub fn StickySections(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", &caller_class])
    };

    view! { <div class=root_class>{children()}</div> }
}

/// One section of the pile, as tall as the screen unless its class says
/// otherwise. Its other attributes reach the `<section>` through `attr:`.
#[component]
pub fn StickySection(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["sticky top-0 flex h-svh flex-col", &caller_class])
    };

    view! { <section class=root_class>{children()}</section> }
}
