use dioxus::prelude::*;
use ndekoui_dioxus::dismiss::{DismissOptions, use_dismiss};
use ndekoui_dioxus::motion::{
    MorphOptions, MorphSwap, PresenceMotion, Target, Transition, use_morph, use_morph_group,
    use_presence, without_moves,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// How a popover moves when its caller gives no transition.
const DEFAULT_TRANSITION: Transition = Transition::spring(0.4, 0.1);

/// What the trigger and the content share as they turn into each other.
const FRAME: &str = "popover-trigger";

const LABEL: &str = "popover-button";

const CONTENT: &str = "surface-raised absolute overflow-hidden rounded-xl p-2";

/// The looks of the content as it comes, rests and goes, on top of the
/// morph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphingPopoverVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

/// No look of its own: the content comes out of the trigger.
impl Default for MorphingPopoverVariants {
    fn default() -> Self {
        Self {
            initial: Target::NONE,
            animate: Target::NONE,
            exit: Target::NONE,
        }
    }
}

#[derive(Clone, Copy)]
struct PopoverContext {
    is_open: Memo<bool>,
    own_open: Signal<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    motion: Memo<PresenceMotion>,
    content_id: CopyValue<String>,
}

impl PopoverContext {
    fn set_open(self, open: bool) {
        let mut own_open = self.own_open;
        own_open.set(open);
        let on_open_change = *self.on_open_change.peek();
        if let Some(on_open_change) = on_open_change {
            on_open_change.call(open);
        }
    }
}

/// The content stays in the page while it turns back into the trigger.
fn content_motion(
    variants: MorphingPopoverVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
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

/// Groups a trigger and the content it turns into.
#[component]
pub fn MorphingPopover(
    /// How the trigger turns into the content and back.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
    /// Whether the popover starts open.
    #[props(default)]
    default_open: bool,
    /// Whether the popover is open, for a popover the caller controls.
    open: Option<bool>,
    /// Called with whether the popover is open when it opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// The looks of the content as it comes, rests and goes, on top of the
    /// morph.
    #[props(default)]
    variants: MorphingPopoverVariants,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let own_open = use_signal(|| default_open);
    let is_open = use_memo(use_reactive((&open,), move |(open,)| {
        open.unwrap_or(own_open())
    }));
    let mut latest_change = use_hook(|| CopyValue::new(on_open_change));
    latest_change.set(on_open_change);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = use_memo(use_reactive(
        (&variants, &transition),
        move |(variants, transition)| {
            let reduces_motion = should_reduce_motion();
            content_motion(variants, transition, reduces_motion)
        },
    ));
    let id = use_id();
    use_context_provider(|| PopoverContext {
        is_open,
        own_open,
        on_open_change: latest_change,
        motion,
        content_id: CopyValue::new(format!("popover-content-{id}")),
    });
    let group = use_morph_group(is_open(), transition, MorphSwap::Crossfade);
    use_context_provider(|| group);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative flex items-center justify-center", &caller_class]);

    rsx! {
        div { class: root_class, {children} }
    }
}

/// The button that turns into the content.
#[component]
pub fn MorphingPopoverTrigger(
    /// Whether the button itself turns into the content, rather than a
    /// frame around it.
    #[props(default)]
    as_child: bool,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<PopoverContext>();
    let frame = use_morph(MorphOptions::source(FRAME));
    let expanded = (context.is_open)().to_string();
    let controls = context.content_id.cloned();
    if as_child {
        return rsx! {
            button {
                r#type: "button",
                class,
                "data-ndekoui-morph": frame.mark(),
                onmounted: move |_| frame.on_mounted(),
                onclick: move |_| context.set_open(true),
                aria_expanded: expanded,
                aria_controls: controls,
                ..attributes,
                {children}
            }
        };
    }

    rsx! {
        div {
            "data-ndekoui-morph": frame.mark(),
            onmounted: move |_| frame.on_mounted(),
            onclick: move |_| context.set_open(true),
            LabelButton { class, expanded, controls, attributes, {children} }
        }
    }
}

/// The button inside the frame, which moves on its own.
#[component]
fn LabelButton(
    class: Option<String>,
    expanded: String,
    controls: String,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let label = use_morph(MorphOptions::source(LABEL));

    rsx! {
        button {
            class,
            "data-ndekoui-morph": label.mark(),
            onmounted: move |_| label.on_mounted(),
            aria_expanded: expanded,
            aria_controls: controls,
            ..attributes,
            {children}
        }
    }
}

/// What the trigger turns into. A press outside and Escape turn it back.
#[component]
pub fn MorphingPopoverContent(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<PopoverContext>();
    let motion = (context.motion)();
    let presence = use_presence((context.is_open)(), motion);

    rsx! {
        if presence.is_mounted() {
            PopoverFrame {
                class,
                style: presence.style(),
                presence_mark: presence.mark(),
                on_element: move |event| presence.on_mounted(event),
                {children}
            }
        }
    }
}

/// The content while the page has it.
#[component]
fn PopoverFrame(
    class: Option<String>,
    style: String,
    presence_mark: Option<String>,
    on_element: EventHandler<MountedEvent>,
    children: Element,
) -> Element {
    let context = use_context::<PopoverContext>();
    let frame = use_morph(MorphOptions::layer(FRAME));
    let content_id = context.content_id.cloned();
    use_dismiss(DismissOptions {
        open: (context.is_open)(),
        popup_id: Some(content_id.clone()),
        on_dismiss: Some(use_callback(move |_| context.set_open(false))),
        ..DismissOptions::new()
    });
    let caller_class = class.unwrap_or_default();
    let mounted = move |event| {
        on_element.call(event);
        frame.on_mounted();
    };

    rsx! {
        div {
            id: content_id,
            role: "dialog",
            aria_modal: "true",
            class: cn(&[CONTENT, &caller_class]),
            style,
            "data-ndekoui-presence": presence_mark,
            "data-ndekoui-morph": frame.mark(),
            onmounted: mounted,
            {children}
        }
    }
}
