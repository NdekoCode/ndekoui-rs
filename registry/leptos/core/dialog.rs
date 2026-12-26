#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::ev;
use leptos::html::Dialog as DialogTag;
use leptos::prelude::*;
use leptos::web_sys::EventTarget;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_leptos::portal::Portal;
use ndekoui_leptos::scroll_lock::use_scroll_lock;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Option<Target>,
}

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
    is_open: Signal<bool>,
    own_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    motion: Signal<PresenceMotion>,
    base_id: StoredValue<String>,
}

impl DialogContext {
    fn set_open(self, open: bool) {
        self.own_open.set(open);
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(open);
        }
    }

    fn dialog_id(self) -> String {
        let base = self.base_id.get_value();
        format!("motion-ui-dialog-{base}")
    }

    fn title_id(self) -> String {
        let base = self.base_id.get_value();
        format!("motion-ui-dialog-title-{base}")
    }

    fn description_id(self) -> String {
        let base = self.base_id.get_value();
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

#[component]
pub fn Dialog(
    #[prop(into, optional)] variants: Signal<DialogVariants>,
    #[prop(into, default = Signal::stored(DEFAULT_TRANSITION))] transition: Signal<Transition>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] open: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    let own_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let given = open.get();
        given.unwrap_or_else(|| own_open.get())
    });
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || {
        let reduces_motion = should_reduce_motion.get();
        dialog_motion(variants.get(), transition.get(), reduces_motion)
    });
    use_scroll_lock(is_open);
    let context = DialogContext {
        is_open,
        own_open,
        on_open_change,
        motion,
        base_id: StoredValue::new(use_id()),
    };

    view! { <Provider value=context>{children()}</Provider> }
}

#[component]
pub fn DialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let trigger_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[TRIGGER, &caller_class])
    };

    view! {
        <button on:click=move |_| context.set_open(true) class=trigger_class>
            {children()}
        </button>
    }
}

#[component]
pub fn DialogContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let is_shown = RwSignal::new(false);
    Effect::new(move |_| is_shown.set(context.is_open.get()));
    let presence = use_presence(is_shown, context.motion);
    let children = StoredValue::new(children);
    let content_class = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CONTENT, &caller_class])
    });
    let style = Signal::derive(move || presence.style());

    view! {
        <Portal>
            <Show when=move || presence.is_mounted()>
                <Modal class=content_class style=style presence_node=presence.node()>
                    {children.with_value(|children| children())}
                </Modal>
            </Show>
        </Portal>
    }
}

#[component]
fn Modal(
    class: Signal<String>,
    style: Signal<String>,
    presence_node: ndekoui_leptos::motion::PresenceNode,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let dialog = NodeRef::<DialogTag>::new();
    Effect::new(move |_| {
        let Some(dialog) = dialog.get() else {
            return;
        };
        if dialog.open() {
            return;
        }
        let _ = dialog.show_modal();
    });
    on_cleanup(move || {
        let loaded = dialog.try_get_untracked();
        if let Some(dialog) = loaded.flatten() {
            dialog.close();
        }
    });
    let cancel = move |event: ev::Event| {
        event.prevent_default();
        if context.is_open.get_untracked() {
            context.set_open(false);
        }
    };
    let press = move |event: ev::MouseEvent| {
        let Some(dialog) = dialog.get_untracked() else {
            return;
        };
        let own: EventTarget = dialog.into();
        let is_backdrop = event.target() == Some(own);
        if is_backdrop {
            context.set_open(false);
        }
    };

    view! {
        <dialog
            node_ref=BothNodes(dialog, presence_node)
            id=context.dialog_id()
            aria-labelledby=context.title_id()
            aria-describedby=context.description_id()
            aria-modal="true"
            role="dialog"
            on:click=press
            on:cancel=cancel
            class=move || class.get()
            style=move || style.get()
        >
            <div class="w-full">{children()}</div>
        </dialog>
    }
}

#[component]
pub fn DialogHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let header_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["flex flex-col space-y-1.5", &caller_class])
    };

    view! { <div class=header_class>{children()}</div> }
}

#[component]
pub fn DialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let title_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["text-foreground text-lg font-semibold", &caller_class])
    };

    view! {
        <h2 id=context.title_id() class=title_class>
            {children()}
        </h2>
    }
}

#[component]
pub fn DialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let description_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["text-muted-foreground text-[13px]", &caller_class])
    };

    view! {
        <p id=context.description_id() class=description_class>
            {children()}
        </p>
    }
}

#[component]
pub fn DialogClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let close_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CLOSE, &caller_class])
    };
    let content = match children {
        Some(children) => children(),
        None => view! { <XIcon class="size-4" /> }.into_any(),
    };

    view! {
        <button
            on:click=move |_| context.set_open(false)
            type="button"
            aria-label="Close dialog"
            class=close_class
            disabled=move || disabled.get()
        >
            {content}
            <span class="sr-only">"Close"</span>
        </button>
    }
}
