use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

/// How an accordion moves when its caller gives no transition.
const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// What an attribute without a value holds.
const PRESENT: &str = "";

/// The looks of a content panel at both ends, on top of its height and its
/// fade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccordionVariants {
    pub expanded: Target,
    pub collapsed: Target,
}

/// No look of its own: the panel opens by its height and its opacity.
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
    expanded: Memo<Option<String>>,
    own_expanded: Signal<Option<String>>,
    is_controlled: bool,
    on_value_change: Option<EventHandler<Option<String>>>,
    motion: Memo<PresenceMotion>,
}

impl AccordionContext {
    fn is_expanded(self, value: &str) -> bool {
        let expanded = self.expanded.read();
        expanded.as_deref() == Some(value)
    }

    /// Opens the item, or closes it when it is the open one.
    fn toggle(self, value: &str) {
        let is_open = self.expanded.peek().as_deref() == Some(value);
        let next = (!is_open).then(|| value.to_string());
        if !self.is_controlled {
            let mut own_expanded = self.own_expanded;
            own_expanded.set(next.clone());
        }
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.call(next);
        }
    }
}

/// The value of the item around a trigger or a panel.
#[derive(Clone)]
struct ItemValue(String);

/// `look` over a panel's own height and opacity.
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

/// A stack of items where one panel at a time is open.
#[component]
pub fn Accordion(
    #[props(into)] class: Option<String>,
    /// How the panels open and close.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
    /// The looks of an open and of a closed panel, on top of its height and
    /// its opacity.
    #[props(default)]
    variants: AccordionVariants,
    /// The value of the open item, for an accordion the caller controls.
    expanded_value: Option<ReadSignal<Option<String>>>,
    /// Called with the value of the item that opens, or `None` when the open
    /// one closes.
    on_value_change: Option<EventHandler<Option<String>>>,
    children: Element,
) -> Element {
    let own_expanded = use_signal(|| None);
    let expanded = use_memo(move || {
        let Some(given) = expanded_value else {
            return own_expanded();
        };
        given()
    });
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = use_memo(use_reactive(
        (&variants, &transition),
        move |(variants, transition)| {
            let reduces_motion = should_reduce_motion();
            panel_motion(variants, transition, reduces_motion)
        },
    ));
    use_context_provider(|| AccordionContext {
        expanded,
        own_expanded,
        is_controlled: expanded_value.is_some(),
        on_value_change,
        motion,
    });
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);

    rsx! {
        div { class: root_class, aria_orientation: "vertical", {children} }
    }
}

/// One item: a trigger and the panel it opens.
#[component]
pub fn AccordionItem(
    /// What names the item among the others.
    #[props(into)]
    value: String,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let context = use_context::<AccordionContext>();
    let is_expanded = context.is_expanded(&value);
    use_context_provider(|| ItemValue(value));
    let caller_class = class.unwrap_or_default();
    let item_class = cn(&["overflow-hidden", &caller_class]);

    rsx! {
        div {
            class: item_class,
            "data-expanded": expanded_attribute(is_expanded),
            "data-closed": closed_attribute(is_expanded),
            {children}
        }
    }
}

/// The button that opens and closes its item.
#[component]
pub fn AccordionTrigger(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<AccordionContext>();
    let ItemValue(value) = use_context::<ItemValue>();
    let is_expanded = context.is_expanded(&value);
    let caller_class = class.unwrap_or_default();
    let trigger_class = cn(&["group", &caller_class]);

    rsx! {
        button {
            onclick: move |_| context.toggle(&value),
            aria_expanded: is_expanded.to_string(),
            r#type: "button",
            class: trigger_class,
            "data-expanded": expanded_attribute(is_expanded),
            "data-closed": closed_attribute(is_expanded),
            {children}
        }
    }
}

/// The panel its item's trigger opens. It is in the page only while open.
#[component]
pub fn AccordionContent(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<AccordionContext>();
    let ItemValue(value) = use_context::<ItemValue>();
    let is_expanded = context.is_expanded(&value);
    let motion = (context.motion)();
    let presence = use_presence(is_expanded, motion);

    rsx! {
        if presence.is_mounted() {
            div {
                class,
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                {children}
            }
        }
    }
}
