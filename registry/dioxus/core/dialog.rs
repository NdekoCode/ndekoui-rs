#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, Target, Transition, use_page_script, use_presence, without_moves,
};
use ndekoui_dioxus::portal::Portal;
use ndekoui_dioxus::scroll_lock::use_scroll_lock;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

/// How a dialog moves when its caller gives no transition.
const DEFAULT_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT);

const TRIGGER: &str = concat!(
    "inline-flex items-center justify-center rounded-md text-[13px] font-medium ",
    "focus-visible:ring-ring focus-visible:ring-offset-background transition-colors focus-visible:ring-2 focus-visible:outline-hidden ",
    "focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50",
);

const CONTENT: &str = concat!(
    "bg-card text-card-foreground hairline-ring ring-border fixed top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 transform rounded-2xl p-0 shadow-xl shadow-black/8 ",
    "backdrop:bg-black/40 backdrop:backdrop-blur-xs ",
    "open:flex open:flex-col",
);

const CLOSE: &str = concat!(
    "text-muted-foreground absolute top-4 right-4 rounded-md p-1 transition-colors ",
    "hover:bg-foreground/5 hover:text-foreground focus-visible:ring-2 focus-visible:outline-hidden ",
    "focus-visible:ring-ring focus-visible:ring-offset-background focus-visible:ring-offset-2 disabled:pointer-events-none",
);

/// Opens the `<dialog>` as a modal one, and tells when it is open and when
/// the person asks to close it. The backdrop belongs to the dialog's own
/// element. The focus goes back to where it was.
const MODAL: &str = r#"
const focused = document.activeElement;
if (!element.open) {
  element.showModal();
}
dioxus.send("opened");
const cancel = (event) => {
  event.preventDefault();
  dioxus.send("close");
};
listen(element, "cancel", cancel, { passive: false });
listen(element, "click", (event) => {
  if (event.target === element) {
    dioxus.send("close");
  }
});
onClose(() => {
  element.close();
  focused?.focus?.();
});
"#;

/// What `MODAL` sends once the dialog is open.
const OPENED: &str = "opened";

/// The looks of a dialog as it comes, rests and goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogVariants {
    pub initial: Target,
    pub animate: Target,
    /// Without one, the dialog goes at once.
    pub exit: Option<Target>,
}

/// The dialog grows a little as it fades in, and goes at once.
impl Default for DialogVariants {
    fn default() -> Self {
        Self {
            initial: Target {
                opacity: Some(0.0),
                scale: Some(0.9),
                ..Target::NONE
            },
            animate: Target {
                opacity: Some(1.0),
                scale: Some(1.0),
                ..Target::NONE
            },
            exit: None,
        }
    }
}

#[derive(Clone, Copy)]
struct DialogContext {
    is_open: Memo<bool>,
    own_open: Signal<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    motion: Memo<PresenceMotion>,
    base_id: CopyValue<String>,
}

impl DialogContext {
    fn set_open(self, open: bool) {
        let mut own_open = self.own_open;
        own_open.set(open);
        let on_open_change = *self.on_open_change.peek();
        if let Some(on_open_change) = on_open_change {
            on_open_change.call(open);
        }
    }

    fn dialog_id(self) -> String {
        let base = self.base_id.cloned();
        format!("motion-ui-dialog-{base}")
    }

    fn title_id(self) -> String {
        let base = self.base_id.cloned();
        format!("motion-ui-dialog-title-{base}")
    }

    fn description_id(self) -> String {
        let base = self.base_id.cloned();
        format!("motion-ui-dialog-description-{base}")
    }
}

fn exit_transition_of(variants: &DialogVariants, transition: Transition) -> Transition {
    if variants.exit.is_none() {
        return Transition::Instant;
    }
    transition
}

fn dialog_motion(
    variants: DialogVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit.unwrap_or(Target::NONE),
        transition,
        delay: 0.0,
        exit_transition: exit_transition_of(&variants, transition),
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

/// Groups the parts of a dialog, and holds whether it is open.
#[component]
pub fn Dialog(
    /// The looks of the dialog as it comes, rests and goes.
    #[props(default)]
    variants: DialogVariants,
    /// How the dialog moves from one look to the next.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
    /// Whether the dialog starts open.
    #[props(default)]
    default_open: bool,
    /// Called with whether the dialog is open when it opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// Whether the dialog is open, for a dialog the caller controls.
    open: Option<bool>,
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
            dialog_motion(variants, transition, reduces_motion)
        },
    ));
    use_scroll_lock(is_open());
    let base_id = use_id();
    use_context_provider(|| DialogContext {
        is_open,
        own_open,
        on_open_change: latest_change,
        motion,
        base_id: CopyValue::new(base_id),
    });

    rsx! {
        {children}
    }
}

/// The button that opens the dialog.
#[component]
pub fn DialogTrigger(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<DialogContext>();
    let caller_class = class.unwrap_or_default();
    let trigger_class = cn(&[TRIGGER, &caller_class]);

    rsx! {
        button { onclick: move |_| context.set_open(true), class: trigger_class, {children} }
    }
}

/// The dialog itself, a native modal `<dialog>` at the end of the page. A
/// press on its backdrop and Escape close it.
#[component]
pub fn DialogContent(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<DialogContext>();
    let mut is_shown = use_signal(|| false);
    // Shown from an effect, so a dialog that starts open plays its entry.
    // Effects run once the page has the render, and never on the server.
    use_effect(move || is_shown.set((context.is_open)()));
    let motion = (context.motion)();
    let presence = use_presence(is_shown(), motion);
    let mut mounted = use_hook(|| CopyValue::new(None::<MountedEvent>));
    let caller_class = class.unwrap_or_default();
    let content_class = cn(&[CONTENT, &caller_class]);
    // A closed `<dialog>` is not drawn: its entry starts once it is open.
    let start_entry = move |_| {
        let event = mounted.write().take();
        if let Some(event) = event {
            presence.on_mounted(event);
        }
    };

    rsx! {
        Portal {
            if presence.is_mounted() {
                Modal {
                    class: content_class,
                    style: presence.style(),
                    presence_mark: presence.mark(),
                    on_element: move |event| mounted.set(Some(event)),
                    on_opened: start_entry,
                    {children}
                }
            }
        }
    }
}

/// The native dialog, modal from the moment the page has it until it goes.
#[component]
fn Modal(
    class: String,
    style: String,
    presence_mark: Option<String>,
    on_element: EventHandler<MountedEvent>,
    on_opened: EventHandler<()>,
    children: Element,
) -> Element {
    let context = use_context::<DialogContext>();
    let page = use_page_script(MODAL, move |message: String| {
        if message == OPENED {
            on_opened.call(());
            return;
        }
        let is_open = *context.is_open.peek();
        if is_open {
            context.set_open(false);
        }
    });
    let keep_element = move |event: MountedEvent| {
        on_element.call(event.clone());
        page.on_mounted(event);
    };

    rsx! {
        dialog {
            id: context.dialog_id(),
            aria_labelledby: context.title_id(),
            aria_describedby: context.description_id(),
            aria_modal: "true",
            role: "dialog",
            class,
            style,
            "data-ndekoui-presence": presence_mark,
            "data-ndekoui-script": page.mark(),
            onmounted: keep_element,
            div { class: "w-full", {children} }
        }
    }
}

/// The title and the description, stacked.
#[component]
pub fn DialogHeader(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_class = class.unwrap_or_default();
    let header_class = cn(&["flex flex-col space-y-1.5", &caller_class]);

    rsx! {
        div { class: header_class, {children} }
    }
}

/// The dialog's title, which labels it.
#[component]
pub fn DialogTitle(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<DialogContext>();
    let caller_class = class.unwrap_or_default();
    let title_class = cn(&["text-foreground text-lg font-semibold", &caller_class]);

    rsx! {
        h2 { id: context.title_id(), class: title_class, {children} }
    }
}

/// The dialog's description.
#[component]
pub fn DialogDescription(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<DialogContext>();
    let caller_class = class.unwrap_or_default();
    let description_class = cn(&["text-muted-foreground text-[13px]", &caller_class]);

    rsx! {
        p { id: context.description_id(), class: description_class, {children} }
    }
}

/// The button in the corner that closes the dialog.
#[component]
pub fn DialogClose(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    /// What the button shows in place of the cross.
    children: Option<Element>,
) -> Element {
    let context = use_context::<DialogContext>();
    let caller_class = class.unwrap_or_default();
    let close_class = cn(&[CLOSE, &caller_class]);

    rsx! {
        button {
            onclick: move |_| context.set_open(false),
            r#type: "button",
            aria_label: "Close dialog",
            class: close_class,
            disabled,
            if let Some(children) = children {
                {children}
            } else {
                XIcon { class: "size-4" }
            }
            span { class: "sr-only", "Close" }
        }
    }
}
