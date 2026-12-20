#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::dismiss::{DismissOptions, use_dismiss};
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{
    MORPH_TRANSITION, MorphOptions, MorphSide, MorphSwap, Presence, PresenceMotion, Target,
    Transition, use_morph, use_morph_group, use_page_script, use_presence, without_moves,
};
use ndekoui_dioxus::portal::Portal;
use ndekoui_dioxus::scroll_lock::use_scroll_lock;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// What the trigger and the dialog share as they turn into each other.
const FRAME: &str = "dialog";

const TITLE: &str = "dialog-title-container";

const SUBTITLE: &str = "dialog-subtitle-container";

const DESCRIPTION: &str = "dialog-description-content";

const IMAGE: &str = "dialog-img";

/// Keeps the focus inside the dialog, on its first control each time it
/// opens.
const HOLD_FOCUS: &str = r#"
const FOCUSABLE =
  'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])';
const controls = () => Array.from(element.querySelectorAll(FOCUSABLE));
onTold = (state) => {
  if (state === "open") {
    controls().at(0)?.focus();
  }
};
const loopFocus = (event) => {
  if (event.key !== "Tab") {
    return;
  }
  const found = controls();
  let leaving = found.at(-1);
  let entering = found.at(0);
  if (event.shiftKey) {
    leaving = found.at(0);
    entering = found.at(-1);
  }
  const isLeaving = leaving !== undefined && document.activeElement === leaving;
  if (isLeaving) {
    event.preventDefault();
    entering.focus();
  }
};
listen(window, "keydown", loopFocus, { passive: false });
"#;

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// The looks of a part of the dialog as it comes, rests and goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphingDialogVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
    /// How the part comes, when it does not follow the dialog.
    pub transition: Option<Transition>,
    /// How long the part waits before it comes, in seconds.
    pub delay: f64,
    /// How the part goes, when it does not follow the dialog.
    pub exit_transition: Option<Transition>,
}

/// No look: the part comes and goes with the dialog.
impl Default for MorphingDialogVariants {
    fn default() -> Self {
        Self {
            initial: Target::NONE,
            animate: Target::NONE,
            exit: Target::NONE,
            transition: None,
            delay: 0.0,
            exit_transition: None,
        }
    }
}

#[derive(Clone, Copy)]
struct DialogContext {
    is_open: Signal<bool>,
    transition: Memo<Transition>,
    should_reduce_motion: ReadSignal<bool>,
    id: CopyValue<String>,
}

impl DialogContext {
    /// `part` with the dialog's own number, as an id.
    fn id_of(self, part: &str) -> String {
        let id = self.id.cloned();
        format!("motion-ui-morphing-dialog-{part}-{id}")
    }

    fn close(self) {
        let mut is_open = self.is_open;
        is_open.set(false);
    }

    fn toggle(self) {
        let mut is_open = self.is_open;
        is_open.toggle();
    }
}

fn state_of(is_open: bool) -> &'static str {
    if is_open {
        return "open";
    }
    "closed"
}

fn part_motion(
    variants: MorphingDialogVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition: variants.transition.unwrap_or(transition),
        delay: variants.delay,
        exit_transition: variants.exit_transition.unwrap_or(transition),
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

/// Plays `variants` on a part of the dialog, from the moment the page has
/// the dialog.
fn use_part_presence(context: DialogContext, variants: MorphingDialogVariants) -> Presence {
    let mut is_shown = use_signal(|| false);
    // Shown from an effect, so the part plays its entry. Effects run once
    // the page has the render, and never on the server.
    use_effect(move || is_shown.set((context.is_open)()));
    let reduces_motion = (context.should_reduce_motion)();
    let motion = part_motion(variants, (context.transition)(), reduces_motion);
    use_presence(is_shown(), motion)
}

/// Adds a part to the morph, on the side it is drawn on.
fn part_options(name: &str) -> MorphOptions {
    let side = try_consume_context::<MorphSide>();
    let side = side.unwrap_or(MorphSide::Layer);
    MorphOptions {
        side,
        ..MorphOptions::source(name)
    }
}

/// Groups a trigger and the dialog it turns into.
#[component]
pub fn MorphingDialog(
    /// How the trigger turns into the dialog and back.
    #[props(default = MORPH_TRANSITION)]
    transition: Transition,
    children: Element,
) -> Element {
    let is_open = use_signal(|| false);
    let latest_transition = use_memo(use_reactive((&transition,), |(transition,)| transition));
    let should_reduce_motion = use_prefers_reduced_motion();
    let id = use_id();
    use_context_provider(|| DialogContext {
        is_open,
        transition: latest_transition,
        should_reduce_motion,
        id: CopyValue::new(id),
    });
    let group = use_morph_group(is_open(), transition, MorphSwap::Crossfade);
    use_context_provider(|| group);

    rsx! {
        {children}
    }
}

/// The button that turns into the dialog.
#[component]
pub fn MorphingDialogTrigger(
    #[props(into)] class: Option<String>,
    /// The button's inline style. A `border-radius` in pixels given here
    /// keeps its shape on the way.
    #[props(into)]
    style: Option<String>,
    children: Element,
) -> Element {
    let context = use_context::<DialogContext>();
    use_context_provider(|| MorphSide::Source);
    let frame = use_morph(MorphOptions::source(FRAME));
    let mut button = use_hook(|| CopyValue::new(None::<MountedEvent>));
    let mut was_open = use_hook(|| CopyValue::new(false));
    // The focus comes back once the dialog has closed. Effects run once the
    // page has the render, and never on the server.
    use_effect(move || {
        let is_open = (context.is_open)();
        let has_closed = *was_open.peek() && !is_open;
        was_open.set(is_open);
        let mounted = button.cloned();
        if !has_closed {
            return;
        }
        if let Some(mounted) = mounted {
            spawn(async move {
                let _ = mounted.set_focus(true).await;
            });
        }
    });
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        let is_enter = key == Key::Enter;
        let is_space = key == Key::Character(" ".to_string());
        if is_enter || is_space {
            event.prevent_default();
            context.toggle();
        }
    };
    let mounted = move |event| {
        button.set(Some(event));
        frame.on_mounted();
    };
    let caller_class = class.unwrap_or_default();
    let trigger_class = cn(&["relative cursor-pointer", &caller_class]);
    let id = context.id.cloned();

    rsx! {
        button {
            class: trigger_class,
            onclick: move |_| context.toggle(),
            onkeydown: press_key,
            style,
            "data-ndekoui-morph": frame.mark(),
            onmounted: mounted,
            aria_haspopup: "dialog",
            aria_expanded: (context.is_open)().to_string(),
            aria_controls: context.id_of("content"),
            aria_label: "Open dialog {id}",
            {children}
        }
    }
}

/// Holds the dialog over a dimmed page, at the end of the page.
#[component]
pub fn MorphingDialogContainer(children: Element) -> Element {
    let context = use_context::<DialogContext>();
    let transition = (context.transition)();
    let motion = PresenceMotion {
        initial: FADED,
        animate: OPAQUE,
        exit: FADED,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    let backdrop = use_presence((context.is_open)(), motion);

    rsx! {
        Portal {
            if backdrop.is_mounted() {
                div {
                    class: "bg-background/40 fixed inset-0 h-full w-full backdrop-blur-xs",
                    style: backdrop.style(),
                    "data-ndekoui-presence": backdrop.mark(),
                    onmounted: move |event| backdrop.on_mounted(event),
                }
                div { class: "fixed inset-0 z-50 flex items-center justify-center", {children} }
            }
        }
    }
}

/// The dialog the trigger turns into. A press outside and Escape close it,
/// and the focus stays inside it.
#[component]
pub fn MorphingDialogContent(
    #[props(into)] class: Option<String>,
    /// The dialog's inline style. A `border-radius` in pixels given here
    /// keeps its shape on the way.
    #[props(into)]
    style: Option<String>,
    children: Element,
) -> Element {
    let context = use_context::<DialogContext>();
    use_context_provider(|| MorphSide::Layer);
    let is_open = (context.is_open)();
    let frame = use_morph(MorphOptions::layer(FRAME));
    let page = use_page_script(HOLD_FOCUS, |_: String| {});
    page.tell(state_of(is_open));
    let content_id = context.id_of("content");
    use_scroll_lock(is_open);
    use_dismiss(DismissOptions {
        open: is_open,
        popup_id: Some(content_id.clone()),
        on_dismiss: Some(use_callback(move |_| context.close())),
        ..DismissOptions::new()
    });
    let mounted = move |event| {
        page.on_mounted(event);
        frame.on_mounted();
    };
    let caller_class = class.unwrap_or_default();

    rsx! {
        div {
            id: content_id,
            class: cn(&["overflow-hidden", &caller_class]),
            style,
            "data-ndekoui-morph": frame.mark(),
            "data-ndekoui-script": page.mark(),
            onmounted: mounted,
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: context.id_of("title"),
            aria_describedby: context.id_of("description"),
            {children}
        }
    }
}

/// The title, which moves from the trigger to the dialog.
#[component]
pub fn MorphingDialogTitle(
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    children: Element,
) -> Element {
    let title = use_morph(part_options(TITLE));

    rsx! {
        div {
            class,
            style,
            "data-ndekoui-morph": title.mark(),
            onmounted: move |_| title.on_mounted(),
            {children}
        }
    }
}

/// The line under the title, which moves with it.
#[component]
pub fn MorphingDialogSubtitle(
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    children: Element,
) -> Element {
    let subtitle = use_morph(part_options(SUBTITLE));

    rsx! {
        div {
            class,
            style,
            "data-ndekoui-morph": subtitle.mark(),
            onmounted: move |_| subtitle.on_mounted(),
            {children}
        }
    }
}

/// The text of the dialog, which the trigger does not show.
#[component]
pub fn MorphingDialogDescription(
    #[props(into)] class: Option<String>,
    /// Whether the text stretches with the dialog on the way, rather than
    /// keep its own size.
    #[props(default)]
    disable_layout_animation: bool,
    /// The looks of the text as it comes, rests and goes.
    #[props(default)]
    variants: MorphingDialogVariants,
    children: Element,
) -> Element {
    let context = use_context::<DialogContext>();
    let presence = use_part_presence(context, variants);
    let part = use_morph(MorphOptions::layer(DESCRIPTION));
    let id = context.id.cloned();
    let mounted = move |event| {
        presence.on_mounted(event);
        if !disable_layout_animation {
            part.on_mounted();
        }
    };

    rsx! {
        if presence.is_mounted() {
            div {
                class,
                style: presence.style(),
                id: "dialog-description-{id}",
                "data-ndekoui-presence": presence.mark(),
                "data-ndekoui-morph": part.mark(),
                onmounted: mounted,
                {children}
            }
        }
    }
}

/// The picture, which grows from the trigger to the dialog.
#[component]
pub fn MorphingDialogImage(
    /// Where the picture is.
    #[props(into)]
    src: String,
    /// What the picture shows, for screen readers.
    #[props(into)]
    alt: String,
    #[props(into)] class: Option<String>,
    /// The picture's inline style. A `border-radius` in pixels given here
    /// keeps its shape on the way.
    #[props(into)]
    style: Option<String>,
) -> Element {
    let image = use_morph(part_options(IMAGE));

    rsx! {
        img {
            src,
            alt,
            class,
            style,
            "data-ndekoui-morph": image.mark(),
            onmounted: move |_| image.on_mounted(),
        }
    }
}

/// The button that closes the dialog.
#[component]
pub fn MorphingDialogClose(
    #[props(into)] class: Option<String>,
    /// The looks of the button as it comes, rests and goes.
    #[props(default)]
    variants: MorphingDialogVariants,
    /// What the button shows in place of the cross.
    children: Option<Element>,
) -> Element {
    let context = use_context::<DialogContext>();
    let presence = use_part_presence(context, variants);
    let caller_class = class.unwrap_or_default();

    rsx! {
        if presence.is_mounted() {
            button {
                onclick: move |_| context.close(),
                r#type: "button",
                aria_label: "Close dialog",
                class: cn(&["absolute top-6 right-6", &caller_class]),
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                if let Some(children) = children {
                    {children}
                } else {
                    XIcon { size: 24.0 }
                }
            }
        }
    }
}
