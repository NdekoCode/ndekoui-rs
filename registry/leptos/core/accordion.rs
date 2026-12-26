use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const PRESENT: &str = "";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccordionVariants {
    pub expanded: Target,
    pub collapsed: Target,
}

impl Default for AccordionVariants {
    fn default() -> Self {
        Self {
            expanded: Target::NONE,
            collapsed: Target::NONE,
        }
    }
}

#[derive(Clone, Copy)]
struct AccordionContext {
    expanded: Signal<Option<String>>,
    own_expanded: RwSignal<Option<String>>,
    is_controlled: bool,
    on_value_change: Option<Callback<Option<String>>>,
    motion: Signal<PresenceMotion>,
}

impl AccordionContext {
    fn is_expanded(self, value: &str) -> bool {
        self.expanded
            .with(|expanded| expanded.as_deref() == Some(value))
    }

    fn toggle(self, value: &str) {
        let current = self.expanded.get_untracked();
        let is_open = current.as_deref() == Some(value);
        let next = (!is_open).then(|| value.to_string());
        if !self.is_controlled {
            self.own_expanded.set(next.clone());
        }
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.run(next);
        }
    }
}

#[derive(Clone, Copy)]
struct ItemValue(StoredValue<String>);

fn panel_look(look: Target, height: Length, opacity: f64) -> Target {
    Target {
        height: look.height.or(Some(height)),
        opacity: look.opacity.or(Some(opacity)),
        ..look
    }
}

fn panel_motion(
    variants: AccordionVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let expanded = panel_look(variants.expanded, Length::Auto, 1.0);
    let collapsed = panel_look(variants.collapsed, Length::Px(0.0), 0.0);
    let motion = PresenceMotion {
        initial: collapsed,
        animate: expanded,
        exit: collapsed,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

fn expanded_attribute(is_expanded: bool) -> Option<&'static str> {
    is_expanded.then_some(PRESENT)
}

fn closed_attribute(is_expanded: bool) -> Option<&'static str> {
    let is_closed = !is_expanded;
    is_closed.then_some(PRESENT)
}

#[component]
pub fn Accordion(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Signal::stored(DEFAULT_TRANSITION))] transition: Signal<Transition>,
    #[prop(into, optional)] variants: Signal<AccordionVariants>,
    #[prop(optional)] expanded_value: Option<Signal<Option<String>>>,
    #[prop(into, optional)] on_value_change: Option<Callback<Option<String>>>,
    children: Children,
) -> impl IntoView {
    let own_expanded = RwSignal::new(None);
    let expanded = expanded_value.unwrap_or_else(|| own_expanded.into());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || {
        let reduces_motion = should_reduce_motion.get();
        panel_motion(variants.get(), transition.get(), reduces_motion)
    });
    let context = AccordionContext {
        expanded,
        own_expanded,
        is_controlled: expanded_value.is_some(),
        on_value_change,
        motion,
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", &caller_class])
    };

    view! {
        <div class=root_class aria-orientation="vertical">
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

#[component]
pub fn AccordionItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<AccordionContext>();
    let value = StoredValue::new(value);
    let is_expanded = Memo::new(move |_| value.with_value(|value| context.is_expanded(value)));
    let item_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["overflow-hidden", &caller_class])
    };

    view! {
        <div
            class=item_class
            data-expanded=move || expanded_attribute(is_expanded.get())
            data-closed=move || closed_attribute(is_expanded.get())
        >
            <Provider value=ItemValue(value)>{children()}</Provider>
        </div>
    }
}

#[component]
pub fn AccordionTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<AccordionContext>();
    let ItemValue(value) = expect_context::<ItemValue>();
    let is_expanded = Memo::new(move |_| value.with_value(|value| context.is_expanded(value)));
    let toggle = move |_| value.with_value(|value| context.toggle(value));
    let trigger_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["group", &caller_class])
    };

    view! {
        <button
            on:click=toggle
            aria-expanded=move || is_expanded.get().to_string()
            type="button"
            class=trigger_class
            data-expanded=move || expanded_attribute(is_expanded.get())
            data-closed=move || closed_attribute(is_expanded.get())
        >
            {children()}
        </button>
    }
}

#[component]
pub fn AccordionContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<AccordionContext>();
    let ItemValue(value) = expect_context::<ItemValue>();
    let is_expanded = Memo::new(move |_| value.with_value(|value| context.is_expanded(value)));
    let presence = use_presence(is_expanded, context.motion);
    let children = StoredValue::new(children);

    view! {
        <Show when=move || presence.is_mounted()>
            <div
                class=move || class.get()
                style=move || presence.style()
                node_ref=presence.node()
            >
                {children.with_value(|children| children())}
            </div>
        </Show>
    }
}
