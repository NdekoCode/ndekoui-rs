#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::ev;
use leptos::html::{Button, Div};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::dismiss::{DismissOptions, use_dismiss};
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{
    BothNodes, MORPH_TRANSITION, MorphOptions, MorphSide, MorphSwap, Presence, PresenceMotion,
    Target, Transition, use_morph, use_morph_group, use_presence, without_moves,
};
use ndekoui_leptos::portal::Portal;
use ndekoui_leptos::scroll_lock::use_scroll_lock;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

/// What the trigger and the dialog share as they turn into each other.
const FRAME: &str = "dialog";

const TITLE: &str = "dialog-title-container";

const SUBTITLE: &str = "dialog-subtitle-container";

const DESCRIPTION: &str = "dialog-description-content";

const IMAGE: &str = "dialog-img";

const FOCUSABLE: &str =
    "button, [href], input, select, textarea, [tabindex]:not([tabindex=\"-1\"])";

const ENTER: &str = "Enter";

const SPACE: &str = " ";

const TAB: &str = "Tab";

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
    is_open: RwSignal<bool>,
    transition: Signal<Transition>,
    should_reduce_motion: Signal<bool>,
    id: StoredValue<String>,
}

impl DialogContext {
    /// `part` with the dialog's own number, as an id.
    fn id_of(self, part: &str) -> String {
        let id = self.id.get_value();
        format!("motion-ui-morphing-dialog-{part}-{id}")
    }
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
fn use_part_presence(context: DialogContext, variants: Signal<MorphingDialogVariants>) -> Presence {
    let is_shown = RwSignal::new(false);
    // Shown from an effect, so the part plays its entry. Effects run after
    // mount, and never on the server.
    Effect::new(move |_| is_shown.set(context.is_open.get()));
    let motion = Signal::derive(move || {
        let reduces_motion = context.should_reduce_motion.get();
        part_motion(variants.get(), context.transition.get(), reduces_motion)
    });
    use_presence(is_shown, motion)
}

/// Adds a part to the morph, on the side it is drawn on.
fn part_options(name: &str) -> MorphOptions {
    let side = use_context::<MorphSide>();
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
    #[prop(into, default = Signal::stored(MORPH_TRANSITION))]
    transition: Signal<Transition>,
    children: Children,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let context = DialogContext {
        is_open,
        transition,
        should_reduce_motion: use_prefers_reduced_motion(),
        id: StoredValue::new(use_id()),
    };
    let group = use_morph_group(is_open, transition, MorphSwap::Crossfade);

    view! {
        <Provider value=context>
            <Provider value=group>{children()}</Provider>
        </Provider>
    }
}

/// The button that turns into the dialog.
#[component]
pub fn MorphingDialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The button's inline style. A `border-radius` in pixels given here
    /// keeps its shape on the way.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let button = NodeRef::<Button>::new();
    let frame = use_morph(MorphOptions::source(FRAME));
    // The focus comes back once the dialog has closed. Effects run after
    // mount, and never on the server.
    Effect::new(move |was_open: Option<bool>| {
        let is_open = context.is_open.get();
        let has_closed = was_open == Some(true) && !is_open;
        if has_closed && let Some(button) = button.get_untracked() {
            let _ = button.focus();
        }
        is_open
    });
    let toggle = move || context.is_open.update(|is_open| *is_open = !*is_open);
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == ENTER;
        let is_space = key == SPACE;
        if is_enter || is_space {
            event.prevent_default();
            toggle();
        }
    };
    let trigger_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative cursor-pointer", &caller_class])
    };
    let id = context.id.get_value();
    let label = format!("Open dialog {id}");

    view! {
        <button
            node_ref=BothNodes(button, frame)
            class=trigger_class
            on:click=move |_| toggle()
            on:keydown=press_key
            style=move || style.get()
            aria-haspopup="dialog"
            aria-expanded=move || context.is_open.get().to_string()
            aria-controls=context.id_of("content")
            aria-label=label
        >
            <Provider value=MorphSide::Source>{children()}</Provider>
        </button>
    }
}

/// Holds the dialog over a dimmed page, at the end of the page's body.
#[component]
pub fn MorphingDialogContainer(children: ChildrenFn) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let motion = Signal::derive(move || {
        let transition = context.transition.get();
        PresenceMotion {
            initial: FADED,
            animate: OPAQUE,
            exit: FADED,
            transition,
            delay: 0.0,
            exit_transition: transition,
            exit_delay: 0.0,
        }
    });
    let backdrop = use_presence(context.is_open, motion);
    let children = StoredValue::new(children);

    view! {
        <Portal>
            <Show when=move || backdrop.is_mounted()>
                <div
                    class="bg-background/40 fixed inset-0 h-full w-full backdrop-blur-xs"
                    style=move || backdrop.style()
                    node_ref=backdrop.node()
                ></div>
                <div class="fixed inset-0 z-50 flex items-center justify-center">
                    {children.with_value(|children| children())}
                </div>
            </Show>
        </Portal>
    }
}

/// The elements of the dialog the Tab key reaches.
fn focusable_elements(dialog: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(found) = dialog.query_selector_all(FOCUSABLE) else {
        return Vec::new();
    };
    let nodes = (0..found.length()).filter_map(|index| found.item(index));
    nodes.filter_map(|node| node.dyn_into().ok()).collect()
}

/// Sends the Tab key from one end of the dialog to the other.
fn loop_focus(event: &ev::KeyboardEvent, dialog: &HtmlElement) {
    let elements = focusable_elements(dialog);
    let mut leaving = elements.last();
    let mut entering = elements.first();
    if event.shift_key() {
        std::mem::swap(&mut leaving, &mut entering);
    }
    let focused = document().active_element();
    let is_leaving = focused.as_ref() == leaving.map(AsRef::as_ref);
    if !is_leaving {
        return;
    }
    if let Some(entering) = entering {
        event.prevent_default();
        let _ = entering.focus();
    }
}

/// The dialog the trigger turns into. A press outside and Escape close it,
/// and the focus stays inside it.
#[component]
pub fn MorphingDialogContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The dialog's inline style. A `border-radius` in pixels given here
    /// keeps its shape on the way.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let is_open = Signal::from(context.is_open);
    let dialog = NodeRef::<Div>::new();
    let frame = use_morph(MorphOptions::layer(FRAME));
    let popup = Signal::derive_local(move || {
        let element = dialog.get()?;
        Some(element.into())
    });
    use_scroll_lock(is_open);
    use_dismiss(DismissOptions {
        open: is_open,
        popup,
        on_dismiss: Some(Callback::new(move |_| context.is_open.set(false))),
        ..DismissOptions::new()
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(dialog) = dialog.get() else {
            return;
        };
        if !is_open.get() {
            return;
        }
        let elements = focusable_elements(&dialog);
        if let Some(first) = elements.first() {
            let _ = first.focus();
        }
        let keys = window_event_listener(ev::keydown, move |event| {
            if event.key() == TAB {
                loop_focus(&event, &dialog);
            }
        });
        on_cleanup(move || keys.remove());
    });
    let content_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["overflow-hidden", &caller_class])
    };

    view! {
        <div
            node_ref=BothNodes(dialog, frame)
            class=content_class
            style=move || style.get()
            role="dialog"
            aria-modal="true"
            aria-labelledby=context.id_of("title")
            aria-describedby=context.id_of("description")
        >
            <Provider value=MorphSide::Layer>{children()}</Provider>
        </div>
    }
}

/// The title, which moves from the trigger to the dialog.
#[component]
pub fn MorphingDialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let title = use_morph(part_options(TITLE));

    view! {
        <div node_ref=title class=move || class.get() style=move || style.get()>
            {children()}
        </div>
    }
}

/// The line under the title, which moves with it.
#[component]
pub fn MorphingDialogSubtitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let subtitle = use_morph(part_options(SUBTITLE));

    view! {
        <div node_ref=subtitle class=move || class.get() style=move || style.get()>
            {children()}
        </div>
    }
}

/// The text of the dialog, which the trigger does not show.
#[component]
pub fn MorphingDialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Whether the text stretches with the dialog on the way, rather than
    /// keep its own size.
    #[prop(optional)]
    disable_layout_animation: bool,
    /// The looks of the text as it comes, rests and goes.
    #[prop(into, optional)]
    variants: Signal<MorphingDialogVariants>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let presence = use_part_presence(context, variants);
    let children = StoredValue::new(children);
    let id = context.id.get_value();
    let description_id = StoredValue::new(format!("dialog-description-{id}"));
    let text = move || children.with_value(|children| children());
    let description = move || {
        if disable_layout_animation {
            return view! {
                <div
                    node_ref=presence.node()
                    class=move || class.get()
                    style=move || presence.style()
                    id=description_id.get_value()
                >
                    {text()}
                </div>
            }
            .into_any();
        }
        let part = use_morph(MorphOptions::layer(DESCRIPTION));
        view! {
            <div
                node_ref=BothNodes(part, presence.node())
                class=move || class.get()
                style=move || presence.style()
                id=description_id.get_value()
            >
                {text()}
            </div>
        }
        .into_any()
    };

    view! { <Show when=move || presence.is_mounted()>{description()}</Show> }
}

/// The picture, which grows from the trigger to the dialog.
#[component]
pub fn MorphingDialogImage(
    /// Where the picture is.
    #[prop(into)]
    src: String,
    /// What the picture shows, for screen readers.
    #[prop(into)]
    alt: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The picture's inline style. A `border-radius` in pixels given here
    /// keeps its shape on the way.
    #[prop(into, optional)]
    style: MaybeProp<String>,
) -> impl IntoView {
    let image = use_morph(part_options(IMAGE));

    view! {
        <img
            node_ref=image
            src=src
            alt=alt
            class=move || class.get()
            style=move || style.get()
        />
    }
}

/// The button that closes the dialog.
#[component]
pub fn MorphingDialogClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The looks of the button as it comes, rests and goes.
    #[prop(into, optional)]
    variants: Signal<MorphingDialogVariants>,
    /// What the button shows in place of the cross.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let context = expect_context::<DialogContext>();
    let presence = use_part_presence(context, variants);
    let children = StoredValue::new(children);
    let content = move || {
        children.with_value(|children| match children {
            Some(children) => children(),
            None => view! { <XIcon size=24.0 /> }.into_any(),
        })
    };
    let close_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["absolute top-6 right-6", &caller_class])
    };

    view! {
        <Show when=move || presence.is_mounted()>
            <button
                node_ref=presence.node()
                on:click=move |_| context.is_open.set(false)
                type="button"
                aria-label="Close dialog"
                class=close_class
                style=move || presence.style()
            >
                {content()}
            </button>
        </Show>
    }
}
