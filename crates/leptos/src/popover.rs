//! Base UI 1.9.0's Popover for Leptos: a root that holds the open state,
//! triggers that open and close it on a press, a portal, a positioner, a
//! popup, a title, a description and a close button, drawn with Base UI's
//! attributes.
//!
//! ```ignore
//! view! {
//!     <PopoverRoot>
//!         <PopoverTrigger>"Share"</PopoverTrigger>
//!         <PopoverPortal>
//!             <PopoverPositioner side=Side::Bottom side_offset=6.0>
//!                 <PopoverPopup>
//!                     <PopoverTitle>"Share this project"</PopoverTitle>
//!                     <PopoverDescription>"Anyone with the link can view it."</PopoverDescription>
//!                     <PopoverClose>"Done"</PopoverClose>
//!                 </PopoverPopup>
//!             </PopoverPositioner>
//!         </PopoverPortal>
//!     </PopoverRoot>
//! }
//! ```
//!
//! The popover is not modal: the page stays usable, the focus moves into
//! the popup as it opens and goes back to the trigger as it closes, and the
//! popup closes on Escape, on a press outside and when the focus leaves
//! it. The popup enters with `data-starting-style`, leaves with
//! `data-ending-style`, and says in `data-instant` when it shows or hides
//! at once.

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::instant_type::popover_after_open_change;
use ndekoui_core::popup::{
    CloseEvent, close_interaction, closed_attribute, is_virtual_click, open_attribute,
};
use ndekoui_core::position::{PositionerOptions, Sides};
use web_sys::{Element, Event, KeyboardEvent, MouseEvent, PointerEvent, TouchEvent};

pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::{InteractionType, OpenChangeReason};
pub use ndekoui_core::position::{Align, Side};

use crate::button::Button;
use crate::dismiss::{DismissOptions, pointer_type_of, use_dismiss};
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrap, FocusTrapOptions, InitialFocusTarget, RestoreFocus,
    default_popup_focus, use_focus_trap,
};
use crate::id::use_id;
use crate::motion::{
    TransitionPresence, TransitionStatus, use_transition_status, use_transition_status_then,
};
use crate::portal::Portal;
use crate::position::{AnchorPosition, use_anchor_position};
use crate::trigger_focus_guards::{
    TriggerFocusGuards, TriggerFocusGuardsOptions, use_trigger_focus_guards,
};

const DIALOG: &str = "dialog";
const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const FALSE: &str = "false";
const KEYBOARD: &str = "keyboard";
const INERT_STYLE: &str = " pointer-events: none;";
const NO_TRANSITION_STYLE: &str = " transition: none;";
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;

/// An element a part loads into the popover's state.
type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

/// Chooses where the focus goes as the popup opens, from what opened it.
type ChooseFocus = Callback<Option<InteractionType>, InitialFocusTarget>;

/// The state every part of one popover reads, as Base UI's `PopoverStore`.
#[derive(Clone, Copy)]
pub struct PopoverContext {
    open: Signal<bool>,
    internal_open: RwSignal<bool>,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    popup_id: StoredValue<String>,
    title_id: RwSignal<Option<String>>,
    description_id: RwSignal<Option<String>>,
    popup: ElementSignal,
    positioner: ElementSignal,
    /// The trigger the popover belongs to while it is in the page.
    active_trigger: ElementSignal,
    triggers: StoredValue<Vec<Element>, LocalStorage>,
    transition: TransitionPresence,
    opened_with: RwSignal<Option<InteractionType>>,
    closed_with: RwSignal<Option<InteractionType>>,
    instant_type: RwSignal<Option<InstantType>>,
    last_reason: RwSignal<Option<OpenChangeReason>>,
    /// The popup's `initial_focus`, read as it opens.
    initial_focus: StoredValue<Option<ChooseFocus>>,
    /// The popup's `final_focus`, read as it closes.
    final_focus: StoredValue<Signal<bool>>,
}

impl PopoverContext {
    /// Whether the popover is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Opens or closes the popover for `reason`, from `trigger` when one
    /// opens it, as Base UI's `PopoverStore.setOpen`: `on_open_change`
    /// hears it first, then the state changes.
    pub fn set_open(
        &self,
        next: bool,
        reason: OpenChangeReason,
        event: Option<&Event>,
        trigger: Option<Element>,
    ) {
        if !next {
            let closed_with = closing_interaction(event);
            self.closed_with.set(closed_with);
        }
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run((next, reason));
        }
        let is_keyboard_click = is_keyboard_click(event);
        let instant_type = popover_after_open_change(next, reason, is_keyboard_click);
        let has_trigger = trigger.is_some();
        if has_trigger || next {
            self.active_trigger.set(trigger);
        }
        self.last_reason.set(Some(reason));
        self.internal_open.set(next);
        self.instant_type.set(instant_type);
    }

    fn is_mounted(&self) -> bool {
        self.transition.is_mounted()
    }

    fn is_starting(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Starting)
    }

    fn is_trigger(&self, element: &Element) -> bool {
        let node: &web_sys::Node = element.as_ref();
        self.triggers
            .with_value(|triggers| triggers.iter().any(|trigger| trigger.contains(Some(node))))
    }

    /// The instant type the parts draw, as Base UI's selector: a move
    /// between triggers means nothing once the popover is closed.
    fn instant_name(&self) -> Option<&'static str> {
        let instant_type = self.instant_type.get()?;
        let is_trigger_change = instant_type == InstantType::TriggerChange;
        let is_open = self.open.get();
        let is_stale = is_trigger_change && !is_open;
        if is_stale {
            return None;
        }
        Some(instant_type.as_str())
    }
}

/// The focus parts of one popover: the trap, for its popup's guards, and
/// the guards around the trigger that opened it.
#[derive(Clone, Copy)]
struct PopoverFocus {
    trap: FocusTrap,
    guards: TriggerFocusGuards,
    /// The guard at the start of the popup, as Base UI's
    /// `beforeContentFocusGuardRef`.
    content_guard: NodeRef<Span>,
}

/// The popup's transition, which tells `on_open_change_complete` when a
/// change has finished, as Base UI's `onOpenChangeComplete`.
fn popover_transition(
    is_open: Signal<bool>,
    on_open_change_complete: Option<Callback<bool>>,
) -> TransitionPresence {
    let Some(on_complete) = on_open_change_complete else {
        return use_transition_status(is_open);
    };
    use_transition_status_then(is_open, on_complete)
}

/// The root of the part, which must be drawn inside one.
fn use_popover() -> PopoverContext {
    let context = use_context::<PopoverContext>();
    context.expect("a popover part is drawn inside PopoverRoot")
}

fn use_popover_focus() -> PopoverFocus {
    let focus = use_context::<PopoverFocus>();
    focus.expect("a popover part is drawn inside PopoverRoot")
}

/// Groups the parts of a popover, as Base UI's `Popover.Root`. It draws no
/// element.
#[component]
pub fn PopoverRoot(
    /// Whether the popover is open, for a popover the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the popover starts open, for a popover it controls itself.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the popover opens or closes, with the reason.
    #[prop(into, optional)]
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    /// Runs once the popover has finished opening or closing, its
    /// animations done, with whether it is open.
    #[prop(into, optional)]
    on_open_change_complete: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let internal_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let controlled = open.get();
        controlled.unwrap_or_else(|| internal_open.get())
    });
    let transition = popover_transition(is_open, on_open_change_complete);
    let context = PopoverContext {
        open: is_open,
        internal_open,
        on_open_change,
        popup_id: StoredValue::new(use_id()),
        title_id: RwSignal::new(None),
        description_id: RwSignal::new(None),
        popup: RwSignal::new_local(None),
        positioner: RwSignal::new_local(None),
        active_trigger: RwSignal::new_local(None),
        triggers: StoredValue::new_local(Vec::new()),
        transition,
        opened_with: RwSignal::new(None),
        closed_with: RwSignal::new(None),
        instant_type: RwSignal::new(None),
        last_reason: RwSignal::new(None),
        initial_focus: StoredValue::new(None),
        final_focus: StoredValue::new(Signal::stored(true)),
    };
    let focus = follow_popover(context);
    view! {
        <Provider value=context>
            <Provider value=focus>{children()}</Provider>
        </Provider>
    }
}

/// The dismissal, the focus trap and the clean-up of one popover. Gives
/// the focus parts its popup reads.
fn follow_popover(context: PopoverContext) -> PopoverFocus {
    let positioner: Signal<Option<Element>, LocalStorage> = context.positioner.into();
    let is_trigger = Callback::new(move |element: Element| context.is_trigger(&element));
    let on_dismiss = Callback::new(move |(reason, event): (OpenChangeReason, Event)| {
        context.set_open(false, reason, Some(&event), None);
    });
    let events = OutsidePressEvents {
        mouse: PressMode::Intentional,
        touch: PressMode::Sloppy,
    };
    use_dismiss(DismissOptions {
        open: context.open,
        popup: positioner,
        escape_key: Signal::stored(true),
        outside_press: Signal::stored(true),
        outside_press_events: Signal::stored(events),
        allows: None,
        is_trigger: Some(is_trigger),
        is_inside_tree: None,
        on_dismiss: Some(on_dismiss),
    });
    let mounted = Signal::derive(move || {
        let is_mounted = context.is_mounted();
        let reason = context.last_reason.get();
        let opened_by_hover = reason == Some(OpenChangeReason::TriggerHover);
        is_mounted && !opened_by_hover
    });
    let choose_focus = Callback::new(move |opened_with: Option<InteractionType>| {
        let chosen = context.initial_focus.get_value();
        let Some(chosen) = chosen else {
            return default_popup_focus(opened_with);
        };
        chosen.run(opened_with)
    });
    let initial_focus = FocusOnOpen::Chosen(choose_focus);
    let return_focus = Signal::derive(move || {
        let final_focus = context.final_focus.get_value();
        final_focus.get()
    });
    let on_focus_out = Callback::new(move |event: ev::FocusEvent| {
        let event: &Event = event.as_ref();
        context.set_open(false, OpenChangeReason::FocusOut, Some(event), None);
    });
    let content_guard = NodeRef::<Span>::new();
    let guards = use_trigger_focus_guards(guard_options(context, content_guard));
    let before_trigger = guards.before_element();
    let inside_elements = Callback::new(move |()| {
        let guard = before_trigger.get_untracked();
        guard.into_iter().collect()
    });
    let trap = use_focus_trap(FocusTrapOptions {
        open: context.open,
        mounted,
        popup: context.popup.into(),
        trigger: context.active_trigger.into(),
        opened_with: context.opened_with.into(),
        closed_with: context.closed_with.into(),
        modal: false,
        initial_focus,
        return_focus,
        restore_focus: RestoreFocus::Popup,
        close_on_focus_out: true,
        on_focus_out: Some(on_focus_out),
        previous_focusable: context.active_trigger.into(),
        next_focusable: guards.after_element(),
        inside_elements: Some(inside_elements),
        ..FocusTrapOptions::new()
    });
    let focus = PopoverFocus {
        trap,
        guards,
        content_guard,
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_open = context.open.get();
        if !is_open {
            context.opened_with.set(None);
        }
    });
    Effect::new(move |_| {
        let is_mounted = context.is_mounted();
        if is_mounted {
            return;
        }
        context.active_trigger.set(None);
        context.popup.set(None);
        context.positioner.set(None);
    });
    focus
}

/// The guards around a popover's trigger, as Base UI's `PopoverTrigger`
/// sets up `useTriggerFocusGuards`.
fn guard_options(
    context: PopoverContext,
    content_guard: NodeRef<Span>,
) -> TriggerFocusGuardsOptions {
    let content_guard = Signal::derive_local(move || {
        let span = content_guard.get()?;
        Some(span.into())
    });
    let on_close = Callback::new(move |event: ev::FocusEvent| {
        let event: &Event = event.as_ref();
        context.set_open(false, OpenChangeReason::FocusOut, Some(event), None);
    });
    TriggerFocusGuardsOptions {
        trigger: context.active_trigger.into(),
        positioner: context.positioner.into(),
        content_guard,
        on_close,
    }
}

/// A button that opens and closes the popover, as Base UI's
/// `Popover.Trigger`. While the popover it opened is open, a hidden guard
/// stands on each side of it, so the Tab key leaving the trigger enters
/// the popup and the Tab key leaving the popup closes it.
#[component]
pub fn PopoverTrigger(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// The button's id, else a generated one.
    #[prop(into, optional)]
    id: Option<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_popover();
    let generated_id = use_id();
    let id = id.unwrap_or(generated_id);
    let node = RwSignal::new_local(None::<Element>);
    let opened_here = Signal::derive(move || {
        let is_open = context.open.get();
        let trigger = context.active_trigger.get();
        let element = node.get();
        let is_active = is_same(trigger.as_ref(), element.as_ref());
        is_open && is_active
    });
    let expanded = move || bool_text(opened_here.get());
    let controls = move || {
        let is_opened_here = opened_here.get();
        if !is_opened_here {
            return None;
        }
        let popup_id = context.popup_id.get_value();
        Some(popup_id)
    };
    let popup_open = move || open_attribute(opened_here.get());
    let pressed = move || {
        let is_opened_here = opened_here.get();
        let reason = context.last_reason.get();
        let by_press = reason == Some(OpenChangeReason::TriggerPress);
        let is_pressed = is_opened_here && by_press;
        is_pressed.then_some(PRESENT)
    };
    let last_pointer = StoredValue::new(String::new());
    let on_pointer_down = Callback::new(move |event: ev::PointerEvent| {
        let pointer_type = event.pointer_type();
        last_pointer.set_value(pointer_type);
    });
    let on_click = Callback::new(move |event: ev::MouseEvent| {
        let interaction = click_interaction(&event, last_pointer);
        let element = node.get_untracked();
        let is_open = context.open.get_untracked();
        let is_opened_here = opened_here.get_untracked();
        // A press on the trigger that opened the popover closes it; a press
        // on another trigger moves it there.
        let closes = is_open && is_opened_here;
        let event: &Event = event.as_ref();
        if closes {
            context.set_open(false, OpenChangeReason::TriggerPress, Some(event), None);
            return;
        }
        let opened_with = interaction_of(&interaction);
        context.opened_with.set(opened_with);
        context.set_open(true, OpenChangeReason::TriggerPress, Some(event), element);
    });
    let trigger_id = id.clone();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let found = document().get_element_by_id(&trigger_id);
        let Some(element) = found else {
            return;
        };
        context.triggers.update_value(|triggers| {
            triggers.push(element.clone());
        });
        node.set(Some(element));
    });
    on_cleanup(move || {
        let element = node.try_get_untracked().flatten();
        let Some(element) = element else {
            return;
        };
        let _ = context.triggers.try_update_value(|triggers| {
            triggers.retain(|trigger| !is_same(Some(trigger), Some(&element)));
        });
    });
    let guards = use_popover_focus().guards;
    // Base UI draws the guards while this trigger's popover is open and
    // the popup does not trap the focus, which a popover never does here.
    let before_guard = move || {
        let is_opened_here = opened_here.get();
        is_opened_here.then(|| {
            view! { <FocusGuard on_focus=guards.before_focus() node_ref=guards.before_node() untyped=true/> }
        })
    };
    let after_guard = move || {
        let is_opened_here = opened_here.get();
        is_opened_here.then(|| {
            view! { <FocusGuard on_focus=guards.after_focus() node_ref=guards.after_node() untyped=true/> }
        })
    };
    // The interceptor takes its content as a closure that may run again.
    let children = StoredValue::new(children);
    view! {
        <AttributeInterceptor let:attrs>
            {before_guard}
            <Button
                class=class
                disabled=disabled
                on_click=on_click
                on_pointer_down=on_pointer_down
                attr:data-base-ui-click-trigger=PRESENT
                attr:id=id.clone()
                attr:aria-haspopup=DIALOG
                attr:aria-expanded=expanded
                attr:aria-controls=controls
                attr:data-popup-open=popup_open
                attr:data-pressed={pressed}
                {..attrs}
            >
                {children.with_value(|children| children())}
            </Button>
            {after_guard}
        </AttributeInterceptor>
    }
}

/// Draws its children in a portal while the popover is in the page, as
/// Base UI's `Popover.Portal`.
#[component]
pub fn PopoverPortal(
    /// The element the portal draws in, else the end of `<body>`, as Base
    /// UI's `container`.
    #[prop(optional)]
    container: Option<Signal<Option<Element>, LocalStorage>>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_popover();
    let is_mounted = move || context.is_mounted();
    view! {
        <Show when=is_mounted>
            {
                let children = children.clone();
                view! { <Portal nostrip:container=container>{children()}</Portal> }
            }
        </Show>
    }
}

/// The placement the popup reads.
#[derive(Clone, Copy)]
struct PositionerContext {
    anchored: AnchorPosition,
}

fn use_positioner() -> PositionerContext {
    let context = use_context::<PositionerContext>();
    context.expect("a popover popup is drawn inside PopoverPositioner")
}

/// Places the popup against the trigger that opened it, as Base UI's
/// `Popover.Positioner`.
#[component]
pub fn PopoverPositioner(
    /// The side of the trigger the popup takes.
    #[prop(into, default = Signal::stored(Side::Bottom))]
    side: Signal<Side>,
    /// Pixels between the trigger and the popup.
    #[prop(into, optional)]
    side_offset: Signal<f64>,
    /// How the popup lines up with the trigger along that side.
    #[prop(into, default = Signal::stored(Align::Center))]
    align: Signal<Align>,
    /// Pixels the popup moves along that side.
    #[prop(into, optional)]
    align_offset: Signal<f64>,
    /// Pixels the popup keeps from the edges of the page.
    #[prop(default = DEFAULT_COLLISION_PADDING)]
    collision_padding: f64,
    /// Whether the popup stays in view while its trigger scrolls out.
    #[prop(optional)]
    sticky: bool,
    /// The element the popup is placed against while it holds one, else
    /// the trigger that opened it, as Base UI's `anchor`.
    #[prop(optional)]
    anchor: Option<Signal<Option<Element>, LocalStorage>>,
    /// The positioner's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_popover();
    let options = Signal::derive(move || PositionerOptions {
        side: side.get(),
        side_offset: side_offset.get(),
        align: align.get(),
        align_offset: align_offset.get(),
        collision_padding: Sides::all(collision_padding),
        sticky,
        arrow_padding: DEFAULT_ARROW_PADDING,
        ..PositionerOptions::default()
    });
    let anchored = use_anchor_position(options);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let chosen = anchor.and_then(|anchor| anchor.get());
        let trigger = context.active_trigger.get();
        let element = chosen.or(trigger);
        anchored.set_anchor(element);
    });
    Effect::new(move |_| {
        let element = anchored.positioner();
        context.positioner.set(element);
    });
    on_cleanup(move || {
        context.positioner.try_set(None);
    });
    provide_context(PositionerContext { anchored });
    let style = move || {
        let mut style = anchored.positioner_style();
        let is_open = context.open.get();
        if !is_open {
            style.push_str(INERT_STYLE);
        }
        let is_starting = context.is_starting();
        if is_starting {
            style.push_str(NO_TRANSITION_STYLE);
        }
        style
    };
    let open = move || open_attribute(context.open.get());
    let closed = move || closed_attribute(context.open.get());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || presence_attribute(anchored.anchor_hidden());
    let instant = move || context.instant_name();
    view! {
        <div
            node_ref=anchored.positioner_node()
            role=PRESENTATION
            class=move || class.get()
            style=style
            data-open=open
            data-closed=closed
            data-side=side_name
            data-align=align_name
            data-anchor-hidden=anchor_hidden
            data-instant=instant
        >
            {children()}
        </div>
    }
}

/// The popup's node: the popover's state and its transition both follow
/// it.
#[derive(Clone, Copy)]
struct PopupNode {
    element: ElementSignal,
    transition: TransitionPresence,
}

impl<E: ElementType> NodeRefContainer<E> for PopupNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
        let node = self.transition.node();
        NodeRefContainer::<E>::load(node, element);
    }
}

/// The container of the popover's contents, as Base UI's `Popover.Popup`:
/// a dialog that takes the focus as it opens.
#[component]
pub fn PopoverPopup(
    /// The popup's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Chooses where the focus goes as the popup opens, from what opened
    /// it, as Base UI's `initialFocus` function; else the popup's default.
    #[prop(into, optional)]
    initial_focus: Option<ChooseFocus>,
    /// Whether the focus goes back to the trigger as the popup closes, as
    /// Base UI's `finalFocus`.
    #[prop(into, default = Signal::stored(true))]
    final_focus: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_popover();
    context.initial_focus.set_value(initial_focus);
    context.final_focus.set_value(final_focus);
    let focus = use_popover_focus();
    let trap = focus.trap;
    let anchored = use_positioner().anchored;
    let id = context.popup_id.get_value();
    let labelled_by = move || context.title_id.get();
    let described_by = move || context.description_id.get();
    let open = move || open_attribute(context.open.get());
    let closed = move || closed_attribute(context.open.get());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let instant = move || context.instant_name();
    let starting = move || context.transition.starting_style();
    let ending = move || context.transition.ending_style();
    let style = move || {
        let is_starting = context.is_starting();
        is_starting.then_some(NO_TRANSITION_STYLE.trim_start())
    };
    let popup_node = PopupNode {
        element: context.popup,
        transition: context.transition,
    };
    view! {
        <AttributeInterceptor let:attrs>
            <FocusGuard on_focus=trap.before_guard() node_ref=focus.content_guard/>
            <div
                node_ref=popup_node
                id=id.clone()
                role=DIALOG
                tabindex=-1
                {..attrs}
                data-base-ui-focusable=PRESENT
                aria-labelledby=labelled_by
                aria-describedby=described_by
                class=move || class.get()
                style=style
                data-open=open
                data-closed=closed
                data-side=side_name
                data-align=align_name
                data-instant=instant
                data-starting-style=starting
                data-ending-style=ending
            >
                {children()}
            </div>
            <FocusGuard on_focus=trap.after_guard()/>
        </AttributeInterceptor>
    }
}

/// An arrow that points from the popup to its anchor, as Base UI's
/// `Popover.Arrow`.
#[component]
pub fn PopoverArrow(
    /// The arrow's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = use_popover();
    let anchored = use_positioner().anchored;
    let open = move || open_attribute(context.open.get());
    let closed = move || closed_attribute(context.open.get());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let uncentered = move || presence_attribute(anchored.arrow_uncentered());
    let content = children.map(|children| children());
    view! {
        <div
            node_ref=anchored.arrow_node()
            style=move || anchored.arrow_style()
            aria-hidden=TRUE
            class=move || class.get()
            data-open=open
            data-closed=closed
            data-side=side_name
            data-align=align_name
            data-uncentered=uncentered
        >
            {content}
        </div>
    }
}

/// A heading that labels the popover, as Base UI's `Popover.Title`.
#[component]
pub fn PopoverTitle(
    /// The heading's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_popover();
    let id = use_id();
    context.title_id.set(Some(id.clone()));
    on_cleanup(move || {
        let _ = context.title_id.try_set(None);
    });
    view! {
        <h2 id=id class=move || class.get()>
            {children()}
        </h2>
    }
}

/// A paragraph that describes the popover, as Base UI's
/// `Popover.Description`.
#[component]
pub fn PopoverDescription(
    /// The paragraph's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_popover();
    let id = use_id();
    context.description_id.set(Some(id.clone()));
    on_cleanup(move || {
        let _ = context.description_id.try_set(None);
    });
    view! {
        <p id=id class=move || class.get()>
            {children()}
        </p>
    }
}

/// A button that closes the popover, as Base UI's `Popover.Close`.
#[component]
pub fn PopoverClose(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button is disabled.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let context = use_popover();
    let close = Callback::new(move |event: ev::MouseEvent| {
        let event: &Event = event.as_ref();
        context.set_open(false, OpenChangeReason::ClosePress, Some(event), None);
    });
    view! {
        <Button class=class disabled=disabled on_click=close>
            {children()}
        </Button>
    }
}

fn presence_attribute(is_set: bool) -> Option<&'static str> {
    is_set.then_some(PRESENT)
}

/// Whether the event is a click a key made, whose `detail` is 0.
fn is_keyboard_click(event: Option<&Event>) -> bool {
    let mouse_event = event.and_then(|event| event.dyn_ref::<MouseEvent>());
    let Some(mouse_event) = mouse_event else {
        return false;
    };
    let is_click = mouse_event.type_() == "click";
    let detail = mouse_event.detail();
    is_click && detail == 0
}

/// The pointer a click came from, or `keyboard` for a click a key made.
fn click_interaction(event: &ev::MouseEvent, last_pointer: StoredValue<String>) -> String {
    let detail = event.detail();
    let is_from_key = detail == 0;
    if is_from_key {
        return KEYBOARD.to_string();
    }
    let pointer_type = pointer_type_of(event.as_ref());
    if !pointer_type.is_empty() {
        return pointer_type;
    }
    let last = last_pointer.get_value();
    last_pointer.set_value(String::new());
    last
}

fn interaction_of(name: &str) -> Option<InteractionType> {
    let is_keyboard = name == KEYBOARD;
    if is_keyboard {
        return Some(InteractionType::Keyboard);
    }
    InteractionType::of_pointer_type(name)
}

fn closing_interaction(event: Option<&Event>) -> Option<InteractionType> {
    let event = event?;
    let pointer_type = pointer_type_of(event);
    let close_event = close_event_of(event, &pointer_type);
    close_interaction(close_event, None)
}

fn close_event_of<'a>(event: &Event, pointer_type: &'a str) -> CloseEvent<'a> {
    let is_key = event.is_instance_of::<KeyboardEvent>();
    if is_key {
        return CloseEvent::Key;
    }
    let is_focus = event.is_instance_of::<web_sys::FocusEvent>();
    if is_focus {
        return CloseEvent::Focus;
    }
    let is_touch = event.is_instance_of::<TouchEvent>();
    if is_touch {
        return CloseEvent::Touch;
    }
    let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
        return CloseEvent::Other;
    };
    let detail = mouse_event.detail();
    let is_pointer = event.is_instance_of::<PointerEvent>();
    if is_pointer {
        let is_virtual = is_virtual_click(detail, pointer_type);
        return CloseEvent::Pointer {
            pointer_type,
            is_virtual,
        };
    }
    CloseEvent::Mouse { detail }
}

fn is_same(first: Option<&Element>, second: Option<&Element>) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return false;
    };
    let first: &web_sys::Node = first.as_ref();
    first.is_same_node(Some(second.as_ref()))
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// Whether the popover `probe` sees is open.
    fn is_open_seen(probe: OwnerProbe) -> Option<bool> {
        let seen = probe.read::<PopoverContext>();
        seen.map(|root| root.open.get_untracked())
    }

    /// Whether `probe` sees a popover's focus parts.
    fn sees_focus(probe: OwnerProbe) -> bool {
        let seen = probe.read::<PopoverFocus>();
        seen.is_some()
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <PopoverRoot default_open=true>{first.keep()}</PopoverRoot>
            <PopoverRoot>{second.keep()}</PopoverRoot>
            {after.keep()}
        };
        assert_eq!(is_open_seen(first), Some(true));
        assert_eq!(is_open_seen(second), Some(false));
        assert_eq!(is_open_seen(after), None);
        assert!(!sees_focus(after));
    }
}
