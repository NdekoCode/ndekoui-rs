use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// How a disclosure moves when its caller gives no transition.
const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// The looks of the content at both ends, on top of its height and its
/// fade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisclosureVariants {
    pub expanded: Target,
    pub collapsed: Target,
}

/// No look of its own: the content opens by its height and its opacity.
impl Default for DisclosureVariants {
    fn default() -> Self {
        Self {
            expanded: Target::NONE,
            collapsed: Target::NONE,
        }
    }
}

#[derive(Clone, Copy)]
struct DisclosureContext {
    is_open: Signal<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    motion: Memo<PresenceMotion>,
}

impl DisclosureContext {
    fn toggle(self) {
        let next = !*self.is_open.peek();
        let mut is_open = self.is_open;
        is_open.set(next);
        let on_open_change = *self.on_open_change.peek();
        if let Some(on_open_change) = on_open_change {
            on_open_change.call(next);
        }
    }
}

/// `look` over the content's own height and opacity.
fn content_look(look: Target, height: Length, opacity: f64) -> Target {
    Target {
        height: look.height.or(Some(height)),
        opacity: look.opacity.or(Some(opacity)),
        ..look
    }
}

fn content_motion(
    variants: DisclosureVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let expanded = content_look(variants.expanded, Length::Auto, 1.0);
    let collapsed = content_look(variants.collapsed, Length::Px(0.0), 0.0);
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

/// A trigger and the content it shows and hides.
#[component]
pub fn Disclosure(
    /// Whether the content is open. The trigger still toggles it, and a new
    /// value takes over.
    #[props(default)]
    open: bool,
    /// Called with whether the content is open when the trigger toggles it.
    on_open_change: Option<EventHandler<bool>>,
    #[props(into)] class: Option<String>,
    /// The looks of the open and of the closed content, on top of its height
    /// and its opacity.
    #[props(default)]
    variants: DisclosureVariants,
    /// How the content opens and closes.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
    children: Element,
) -> Element {
    let mut is_open = use_signal(|| open);
    let mut latest_change = use_hook(|| CopyValue::new(on_open_change));
    latest_change.set(on_open_change);
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive((&open,), move |(open,)| {
        let is_same = *is_open.peek() == open;
        if !is_same {
            is_open.set(open);
        }
    }));
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = use_memo(use_reactive(
        (&variants, &transition),
        move |(variants, transition)| {
            let reduces_motion = should_reduce_motion();
            content_motion(variants, transition, reduces_motion)
        },
    ));
    use_context_provider(|| DisclosureContext {
        is_open,
        on_open_change: latest_change,
        motion,
    });

    rsx! {
        div { class, {children} }
    }
}

/// The button that shows and hides the content.
#[component]
pub fn DisclosureTrigger(
    #[props(into)] class: Option<String>,
    /// Runs on a click in place of the toggle, for a disclosure whose
    /// caller changes `open` itself.
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let context = use_context::<DisclosureContext>();
    let is_open = context.is_open;
    let click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event);
            return;
        }
        context.toggle();
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        let is_enter = key == Key::Enter;
        let is_space = key == Key::Character(" ".to_string());
        let is_activation_key = is_enter || is_space;
        if is_activation_key {
            event.prevent_default();
            context.toggle();
        }
    };

    rsx! {
        button {
            class,
            r#type: "button",
            role: "button",
            aria_expanded: is_open().to_string(),
            tabindex: "0",
            onclick: click,
            onkeydown: press_key,
            {children}
        }
    }
}

/// What the trigger shows. It is in the page only while open.
#[component]
pub fn DisclosureContent(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<DisclosureContext>();
    let is_open = (context.is_open)();
    let motion = (context.motion)();
    let presence = use_presence(is_open, motion);
    let id = use_id();
    let caller_class = class.unwrap_or_default();
    let content_class = cn(&["overflow-hidden", &caller_class]);

    rsx! {
        div { class: content_class,
            if presence.is_mounted() {
                div {
                    id,
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    {children}
                }
            }
        }
    }
}
