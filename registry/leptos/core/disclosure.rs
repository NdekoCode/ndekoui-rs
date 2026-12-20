use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

/// How a disclosure moves when its caller gives no transition.
const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const ENTER: &str = "Enter";

const SPACE: &str = " ";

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
    is_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    motion: Signal<PresenceMotion>,
}

impl DisclosureContext {
    fn toggle(self) {
        let next = !self.is_open.get_untracked();
        self.is_open.set(next);
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(next);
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
    #[prop(into, optional)]
    open: Signal<bool>,
    /// Called with whether the content is open when the trigger toggles it.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The looks of the open and of the closed content, on top of its height
    /// and its opacity.
    #[prop(into, optional)]
    variants: Signal<DisclosureVariants>,
    /// How the content opens and closes.
    #[prop(into, default = Signal::stored(DEFAULT_TRANSITION))]
    transition: Signal<Transition>,
    children: Children,
) -> impl IntoView {
    let first_open = open.get_untracked();
    let is_open = RwSignal::new(first_open);
    // Effects run after mount, and never on the server.
    Effect::new(move |synced: Option<bool>| {
        let next = open.get();
        let is_new = synced.is_some_and(|synced| synced != next);
        if is_new {
            is_open.set(next);
        }
        next
    });
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || {
        let reduces_motion = should_reduce_motion.get();
        content_motion(variants.get(), transition.get(), reduces_motion)
    });
    let context = DisclosureContext {
        is_open,
        on_open_change,
        motion,
    };

    view! {
        <div class=move || class.get()>
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

/// The button that shows and hides the content.
#[component]
pub fn DisclosureTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Runs on a click in place of the toggle, for a disclosure whose
    /// caller changes `open` itself.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<DisclosureContext>();
    let click = move |event: ev::MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.run(event);
            return;
        }
        context.toggle();
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == ENTER;
        let is_space = key == SPACE;
        let is_activation_key = is_enter || is_space;
        if is_activation_key {
            event.prevent_default();
            context.toggle();
        }
    };

    view! {
        <button
            class=move || class.get()
            type="button"
            role="button"
            aria-expanded=move || context.is_open.get().to_string()
            tabindex="0"
            on:click=click
            on:keydown=press_key
        >
            {children()}
        </button>
    }
}

/// What the trigger shows. It is in the page only while open.
#[component]
pub fn DisclosureContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<DisclosureContext>();
    let presence = use_presence(context.is_open, context.motion);
    let id = StoredValue::new(use_id());
    let children = StoredValue::new(children);
    let content_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["overflow-hidden", &caller_class])
    };

    view! {
        <div class=content_class>
            <Show when=move || presence.is_mounted()>
                <div
                    id=id.get_value()
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    {children.with_value(|children| children())}
                </div>
            </Show>
        </div>
    }
}
