//! Base UI 1.9.0's Popover for Dioxus: a root that holds the open state,
//! triggers that open and close it on a press, a portal, a positioner, a
//! popup, a title, a description and a close button, drawn with Base UI's
//! attributes.
//!
//! ```ignore
//! rsx! {
//!     PopoverRoot {
//!         PopoverTrigger { "Share" }
//!         PopoverPortal {
//!             PopoverPositioner { side: Side::Bottom, side_offset: 6.0,
//!                 PopoverPopup {
//!                     PopoverTitle { "Share this project" }
//!                     PopoverDescription { "Anyone with the link can view it." }
//!                     PopoverClose { "Done" }
//!                 }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! The popover is not modal: the page stays usable, the focus moves into
//! the popup as it opens and goes back to the trigger as it closes, and the
//! popup closes on Escape, on a press outside and when the focus leaves
//! it. The popup enters with `data-starting-style`, leaves with
//! `data-ending-style`, and says in `data-instant` when it shows or hides
//! at once.

use dioxus::prelude::*;
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::instant_type::popover_after_open_change;
use ndekoui_core::popup::{CloseEvent, close_interaction, closed_attribute, open_attribute};
use ndekoui_core::position::{PositionerOptions, Sides};

pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::{InteractionType, OpenChangeReason};
pub use ndekoui_core::position::{Align, Side};

use crate::button::Button;
use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, RestoreFocus,
    default_popup_focus, use_focus_trap,
};
use crate::id::use_id;
use crate::motion::{
    TransitionPresence, TransitionStatus, use_transition_status, use_transition_status_then,
};
use crate::portal::Portal;
use crate::position::{Anchor, AnchorPosition, use_anchor, use_anchor_position};
use crate::trigger_focus_guards::{
    TriggerFocusGuards, TriggerFocusGuardsOptions, use_trigger_focus_guards,
};

const DIALOG: &str = "dialog";
const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const FALSE: &str = "false";
const NONE: &str = "none";
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;

/// A trigger of the popover: its element's id and the anchor the popup
/// takes when it opens there.
#[derive(Clone, PartialEq)]
struct TriggerRecord {
    id: String,
    anchor: Anchor,
}

/// How a person opened or closed the popover, as the parts saw it.
#[derive(Clone, Copy, Default)]
struct ChangeFacts {
    /// What closed the popover, when it closes.
    closed_with: Option<InteractionType>,
    /// Whether a key pressed the trigger.
    is_keyboard_click: bool,
}

/// The state every part of one popover reads, as Base UI's `PopoverStore`.
#[derive(Clone, Copy)]
pub struct PopoverContext {
    open: Memo<bool>,
    internal_open: Signal<bool>,
    on_open_change: CopyValue<Option<Callback<(bool, OpenChangeReason)>>>,
    popup_id: CopyValue<String>,
    positioner_id: CopyValue<String>,
    title_id: Signal<Option<String>>,
    description_id: Signal<Option<String>>,
    popup_in_page: Signal<bool>,
    positioner_in_page: Signal<bool>,
    /// The id of the trigger the popover belongs to while it is in the page.
    active_trigger: Signal<Option<String>>,
    triggers: Signal<Vec<TriggerRecord>>,
    transition: TransitionPresence,
    opened_with: Signal<Option<InteractionType>>,
    closed_with: Signal<Option<InteractionType>>,
    instant_type: Signal<Option<InstantType>>,
    last_reason: Signal<Option<OpenChangeReason>>,
    /// The popup's `initial_focus`, read as it opens.
    initial_focus: CopyValue<Option<ChooseFocus>>,
    /// The popup's `final_focus`, read as it closes.
    final_focus: CopyValue<bool>,
}

/// Chooses where the focus goes as the popup opens, from what opened it.
type ChooseFocus = Callback<Option<InteractionType>, InitialFocusTarget>;

impl PopoverContext {
    /// Whether the popover is open.
    pub fn is_open(&self) -> bool {
        (self.open)()
    }

    /// Opens or closes the popover from the code, as Base UI's
    /// `PopoverStore.setOpen` with an imperative reason.
    pub fn set_open(&self, next: bool) {
        let facts = ChangeFacts::default();
        self.change(next, OpenChangeReason::ImperativeAction, facts, None);
    }

    /// Opens or closes the popover for `reason`, from the trigger with the
    /// id `trigger` when one opens it: `on_open_change` hears it first,
    /// then the state changes.
    fn change(
        &self,
        next: bool,
        reason: OpenChangeReason,
        facts: ChangeFacts,
        trigger: Option<String>,
    ) {
        if !next {
            let mut closed_with = self.closed_with;
            closed_with.set(facts.closed_with);
        }
        let handler = *self.on_open_change.peek();
        if let Some(handler) = handler {
            handler.call((next, reason));
        }
        let instant_type = popover_after_open_change(next, reason, facts.is_keyboard_click);
        let has_trigger = trigger.is_some();
        if has_trigger || next {
            let mut active_trigger = self.active_trigger;
            active_trigger.set(trigger);
        }
        let mut last_reason = self.last_reason;
        last_reason.set(Some(reason));
        let mut internal_open = self.internal_open;
        internal_open.set(next);
        let mut instant = self.instant_type;
        instant.set(instant_type);
    }

    fn is_starting(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Starting)
    }

    fn popup_id(&self) -> String {
        self.popup_id.cloned()
    }

    /// The popup's id once its element is in the page, for the scripts.
    fn shown_popup_id(&self) -> Option<String> {
        let is_in_page = (self.popup_in_page)();
        if !is_in_page {
            return None;
        }
        let popup_id = self.popup_id();
        Some(popup_id)
    }

    /// The positioner's id once its element is in the page: a press inside
    /// it is not outside the popover.
    fn shown_positioner_id(&self) -> Option<String> {
        let is_in_page = (self.positioner_in_page)();
        if !is_in_page {
            return None;
        }
        let positioner_id = self.positioner_id.cloned();
        Some(positioner_id)
    }

    fn trigger_ids(&self) -> Vec<String> {
        let triggers = self.triggers.read();
        let ids = triggers.iter().map(|trigger| trigger.id.clone());
        ids.collect()
    }

    /// The anchor of the trigger the popover belongs to.
    fn active_anchor(&self) -> Option<Anchor> {
        let active = self.active_trigger.read();
        let active = active.as_deref()?;
        let triggers = self.triggers.read();
        let record = triggers.iter().find(|trigger| trigger.id == active)?;
        Some(record.anchor)
    }

    /// The instant type the parts draw, as Base UI's selector: a move
    /// between triggers means nothing once the popover is closed.
    fn instant_name(&self) -> Option<&'static str> {
        let instant_type = (self.instant_type)()?;
        let is_trigger_change = instant_type == InstantType::TriggerChange;
        let is_open = self.is_open();
        let is_stale = is_trigger_change && !is_open;
        if is_stale {
            return None;
        }
        Some(instant_type.as_str())
    }
}

/// The popup's transition, which tells `on_open_change_complete` when a
/// change has finished, as Base UI's `onOpenChangeComplete`.
fn popover_transition(
    is_open: bool,
    on_open_change_complete: Option<Callback<bool>>,
) -> TransitionPresence {
    let Some(on_complete) = on_open_change_complete else {
        return use_transition_status(is_open);
    };
    use_transition_status_then(is_open, on_complete)
}

/// The root of the part, which must be drawn inside one.
fn use_popover() -> PopoverContext {
    let context = try_consume_context::<PopoverContext>();
    context.expect("a popover part is drawn inside PopoverRoot")
}

/// Groups the parts of a popover, as Base UI's `Popover.Root`. It draws no
/// element.
#[component]
pub fn PopoverRoot(
    /// Whether the popover is open, for a popover the caller controls.
    open: Option<bool>,
    /// Whether the popover starts open, for a popover it controls itself.
    #[props(default)]
    default_open: bool,
    /// Runs when the popover opens or closes, with the reason.
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    /// Runs once the popover has finished opening or closing, its
    /// animations done, with whether it is open.
    on_open_change_complete: Option<Callback<bool>>,
    children: Element,
) -> Element {
    let internal_open = use_signal(|| default_open);
    let is_open = use_memo(use_reactive((&open,), move |(open,)| {
        controlled_or(open, internal_open)
    }));
    let transition = popover_transition(is_open(), on_open_change_complete);
    let popup_id = use_id();
    let positioner_id = use_id();
    let context = use_context_provider(|| PopoverContext {
        open: is_open,
        internal_open,
        on_open_change: CopyValue::new(None),
        popup_id: CopyValue::new(popup_id),
        positioner_id: CopyValue::new(positioner_id),
        title_id: Signal::new(None),
        description_id: Signal::new(None),
        popup_in_page: Signal::new(false),
        positioner_in_page: Signal::new(false),
        active_trigger: Signal::new(None),
        triggers: Signal::new(Vec::new()),
        transition,
        opened_with: Signal::new(None),
        closed_with: Signal::new(None),
        instant_type: Signal::new(None),
        last_reason: Signal::new(None),
        initial_focus: CopyValue::new(None),
        final_focus: CopyValue::new(true),
    });
    let mut latest_handler = context.on_open_change;
    latest_handler.set(on_open_change);
    follow_popover(context);
    rsx! {
        {children}
    }
}

/// The caller's state when it holds one, the popover's own otherwise.
fn controlled_or(open: Option<bool>, internal_open: Signal<bool>) -> bool {
    match open {
        Some(open) => open,
        None => internal_open(),
    }
}

/// The focus guards around the trigger that opened the popover.
#[derive(Clone, Copy)]
struct PopoverGuards(TriggerFocusGuards);

/// The dismissal, the focus trap and the clean-up of one popover.
fn follow_popover(context: PopoverContext) {
    let is_open = context.is_open();
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        let close_event = dismissal.event.close_event();
        let closed_with = close_interaction(close_event, None);
        let facts = ChangeFacts {
            closed_with,
            is_keyboard_click: false,
        };
        context.change(false, dismissal.reason, facts, None);
    });
    let events = OutsidePressEvents {
        mouse: PressMode::Intentional,
        touch: PressMode::Sloppy,
    };
    use_dismiss(DismissOptions {
        open: is_open,
        popup_id: context.shown_positioner_id(),
        trigger_ids: context.trigger_ids(),
        outside_press_events: events,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    let is_mounted = context.transition.is_mounted();
    let reason = (context.last_reason)();
    let opened_by_hover = reason == Some(OpenChangeReason::TriggerHover);
    let mounted = is_mounted && !opened_by_hover;
    let chosen = use_callback(move |opened_with: Option<InteractionType>| {
        let popup_choice = context.initial_focus.cloned();
        let Some(popup_choice) = popup_choice else {
            return default_popup_focus(opened_with);
        };
        popup_choice.call(opened_with)
    });
    let return_focus = context.final_focus.cloned();
    let on_focus_out = use_callback(move |()| {
        let closed_with = close_interaction(CloseEvent::Focus, None);
        let facts = ChangeFacts {
            closed_with,
            is_keyboard_click: false,
        };
        context.change(false, OpenChangeReason::FocusOut, facts, None);
    });
    let active_trigger = (context.active_trigger)();
    // Base UI draws the guards beside the trigger that opened the popover,
    // while the popup does not trap the focus, which a popover never does
    // here.
    let has_trigger = active_trigger.is_some();
    let draws_trigger_guards = is_open && has_trigger;
    let guards = use_trigger_focus_guards(TriggerFocusGuardsOptions {
        open: draws_trigger_guards,
        trigger_id: active_trigger.clone(),
        positioner_id: context.shown_positioner_id(),
        popup_id: context.shown_popup_id(),
        on_close: on_focus_out,
    });
    use_context_provider(|| PopoverGuards(guards));
    use_focus_trap(FocusTrapOptions {
        open: is_open,
        mounted,
        popup_id: context.shown_popup_id(),
        trigger_id: active_trigger.clone(),
        previous_focusable_id: active_trigger,
        next_focusable_id: Some(guards.after_id()),
        inside_ids: vec![guards.before_id()],
        opened_with: (context.opened_with)(),
        closed_with: (context.closed_with)(),
        initial_focus: FocusOnOpen::Chosen(chosen),
        return_focus,
        restore_focus: RestoreFocus::Popup,
        close_on_focus_out: true,
        modal: false,
        on_focus_out: Some(on_focus_out),
        ..FocusTrapOptions::new()
    });
    // A closed popover forgets what opened it. Effects run once the page
    // has the render, and never on the server.
    let forget_opening = use_reactive((&is_open,), move |(is_open,)| {
        if is_open {
            return;
        }
        let mut opened_with = context.opened_with;
        opened_with.set(None);
    });
    use_effect(forget_opening);
    // Once the popup has left the page, no trigger owns it.
    let forget_trigger = use_reactive((&is_mounted,), move |(is_mounted,)| {
        if is_mounted {
            return;
        }
        let mut active_trigger = context.active_trigger;
        active_trigger.set(None);
        let mut popup_in_page = context.popup_in_page;
        popup_in_page.set(false);
        let mut positioner_in_page = context.positioner_in_page;
        positioner_in_page.set(false);
    });
    use_effect(forget_trigger);
}

/// A button that opens and closes the popover, as Base UI's
/// `Popover.Trigger`. Other attributes reach the `<button>` through
/// `attributes`.
#[component]
pub fn PopoverTrigger(
    /// The button's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the button is disabled.
    #[props(default)]
    disabled: bool,
    /// The button's id, else a generated one.
    #[props(into)]
    id: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_popover();
    let generated_id = use_id();
    let id = id.unwrap_or(generated_id);
    let anchor = use_anchor();
    let mut last_pointer = use_signal(String::new);
    let record = TriggerRecord {
        id: id.clone(),
        anchor,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut triggers = context.triggers;
        triggers.write().push(record.clone());
    });
    let removed = id.clone();
    use_drop(move || {
        let mut triggers = context.triggers;
        let written = triggers.try_write();
        if let Ok(mut triggers) = written {
            triggers.retain(|trigger| trigger.id != removed);
        }
    });
    let active_trigger = (context.active_trigger)();
    let is_active = active_trigger.as_deref() == Some(id.as_str());
    let is_open = context.is_open();
    let opened_here = is_open && is_active;
    let expanded = bool_text(opened_here);
    let controls = opened_here.then(|| context.popup_id());
    let popup_open = open_attribute(opened_here);
    let reason = (context.last_reason)();
    let by_press = reason == Some(OpenChangeReason::TriggerPress);
    let is_pressed = opened_here && by_press;
    let pressed = presence_attribute(is_pressed);
    let pointer_down = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        last_pointer.set(pointer_type);
    };
    let key_down = move |_event: KeyboardEvent| {
        last_pointer.set(String::new());
    };
    let clicked = id.clone();
    let click = move |_event: MouseEvent| {
        let pointer_type = last_pointer.peek().clone();
        last_pointer.set(String::new());
        let is_keyboard_click = pointer_type.is_empty();
        // A press on the trigger that opened the popover closes it; a press
        // on another trigger moves it there.
        let is_open = *context.open.peek();
        let is_opened_here = is_active_trigger(context, &clicked);
        let closes = is_open && is_opened_here;
        if closes {
            let close_event = CloseEvent::Pointer {
                pointer_type: &pointer_type,
                is_virtual: is_keyboard_click,
            };
            let closed_with = close_interaction(close_event, None);
            let facts = ChangeFacts {
                closed_with,
                is_keyboard_click,
            };
            context.change(false, OpenChangeReason::TriggerPress, facts, None);
            return;
        }
        let opened_with = interaction_of(&pointer_type);
        let mut opening = context.opened_with;
        opening.set(opened_with);
        let facts = ChangeFacts {
            closed_with: None,
            is_keyboard_click,
        };
        let trigger = Some(clicked.clone());
        context.change(true, OpenChangeReason::TriggerPress, facts, trigger);
    };
    let guards = use_context::<PopoverGuards>().0;
    rsx! {
        if opened_here {
            FocusGuard { id: guards.before_id(), untyped: true }
        }
        Button {
            class,
            disabled,
            onclick: click,
            onpointerdown: pointer_down,
            onkeydown: key_down,
            onmounted: move |event| anchor.on_mounted(event),
            "data-base-ui-click-trigger": PRESENT,
            id,
            "aria-haspopup": DIALOG,
            "aria-expanded": expanded,
            "aria-controls": controls,
            "data-popup-open": popup_open,
            "data-pressed": pressed,
            "data-ndekoui-anchor": anchor.mark(),
            attributes,
            {children}
        }
        if opened_here {
            FocusGuard { id: guards.after_id(), untyped: true }
        }
    }
}

/// Whether the trigger with the id `id` is the one the popover belongs to,
/// read without tracking.
fn is_active_trigger(context: PopoverContext, id: &str) -> bool {
    let active = context.active_trigger.peek();
    active.as_deref() == Some(id)
}

/// The interaction of a press: its pointer, or a key when it has none.
fn interaction_of(pointer_type: &str) -> Option<InteractionType> {
    let is_from_key = pointer_type.is_empty();
    if is_from_key {
        return Some(InteractionType::Keyboard);
    }
    InteractionType::of_pointer_type(pointer_type)
}

/// Draws its children in a portal while the popover is in the page, as
/// Base UI's `Popover.Portal`. While the popover is open, the portal draws
/// the guards that lead the Tab key from the trigger into the popup and out
/// of it.
#[component]
pub fn PopoverPortal(
    /// A selector of the element the portal draws in, else the end of the
    /// page, as Base UI's `container`.
    container: Option<String>,
    children: Element,
) -> Element {
    let context = use_popover();
    let is_mounted = context.transition.is_mounted();
    if !is_mounted {
        return rsx! {};
    }
    let is_open = context.is_open();
    rsx! {
        Portal { guards: is_open, container, {children} }
    }
}

/// The placement the popup reads.
#[derive(Clone, Copy, PartialEq)]
struct PositionerContext {
    anchored: AnchorPosition,
}

fn use_positioner() -> PositionerContext {
    let context = try_consume_context::<PositionerContext>();
    context.expect("a popover popup is drawn inside PopoverPositioner")
}

/// Places the popup against the trigger that opened it, as Base UI's
/// `Popover.Positioner`.
#[component]
pub fn PopoverPositioner(
    /// The side of the trigger the popup takes.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Pixels between the trigger and the popup.
    #[props(default)]
    side_offset: f64,
    /// How the popup lines up with the trigger along that side.
    #[props(default = Align::Center)]
    align: Align,
    /// Pixels the popup moves along that side.
    #[props(default)]
    align_offset: f64,
    /// Pixels the popup keeps from the edges of the page.
    #[props(default = DEFAULT_COLLISION_PADDING)]
    collision_padding: f64,
    /// Whether the popup stays in view while its trigger scrolls out.
    #[props(default)]
    sticky: bool,
    /// The element the popup is placed against, else the trigger that
    /// opened it, as Base UI's `anchor`.
    anchor: Option<Anchor>,
    /// The positioner's classes.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
    let context = use_popover();
    let options = PositionerOptions {
        side,
        side_offset,
        align,
        align_offset,
        collision_padding: Sides::all(collision_padding),
        sticky,
        arrow_padding: DEFAULT_ARROW_PADDING,
        ..PositionerOptions::default()
    };
    let trigger_anchor = context.active_anchor();
    let anchor = anchor.or(trigger_anchor);
    let anchored = use_anchor_position(options, anchor);
    use_context_provider(|| PositionerContext { anchored });
    let mounted = move |event: MountedEvent| {
        anchored.on_positioner_mounted(event);
        let mut in_page = context.positioner_in_page;
        in_page.set(true);
    };
    use_drop(move || {
        let mut in_page = context.positioner_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
    });
    let is_open = context.is_open();
    let is_inert = !is_open;
    let pointer_events = is_inert.then_some(NONE);
    let is_starting = context.is_starting();
    let no_transition = is_starting.then_some(NONE);
    let anchor_hidden = presence_attribute(anchored.anchor_hidden());
    let instant = context.instant_name();
    rsx! {
        div {
            id: context.positioner_id.cloned(),
            "data-ndekoui-positioner": anchored.positioner_mark(),
            onmounted: mounted,
            role: PRESENTATION,
            class,
            style: anchored.positioner_style(),
            opacity: anchored.positioner_opacity(),
            pointer_events,
            transition: no_transition,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-anchor-hidden": anchor_hidden,
            "data-instant": instant,
            {children}
        }
    }
}

/// The container of the popover's contents, as Base UI's `Popover.Popup`:
/// a dialog that takes the focus as it opens. Other attributes reach its
/// `<div>`.
#[component]
pub fn PopoverPopup(
    /// The popup's classes.
    #[props(into)]
    class: Option<String>,
    /// Chooses where the focus goes as the popup opens, from what opened
    /// it, as Base UI's `initialFocus` function; else the popup's default.
    initial_focus: Option<ChooseFocus>,
    /// Whether the focus goes back to the trigger as the popup closes, as
    /// Base UI's `finalFocus`.
    #[props(default = true)]
    final_focus: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_popover();
    let mut chosen_focus = context.initial_focus;
    chosen_focus.set(initial_focus);
    let mut returns_focus = context.final_focus;
    returns_focus.set(final_focus);
    let anchored = use_positioner().anchored;
    let transition = context.transition;
    let labelled_by = (context.title_id)();
    let described_by = (context.description_id)();
    let is_open = context.is_open();
    let is_starting = context.is_starting();
    let no_transition = is_starting.then_some(NONE);
    let instant = context.instant_name();
    let mounted = move |_event: MountedEvent| {
        transition.on_mounted();
        let mut popup_in_page = context.popup_in_page;
        popup_in_page.set(true);
    };
    use_drop(move || {
        let mut in_page = context.popup_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
    });
    rsx! {
        FocusGuard {}
        div {
            id: context.popup_id(),
            role: DIALOG,
            tabindex: -1,
            "data-base-ui-focusable": PRESENT,
            "aria-labelledby": labelled_by,
            "aria-describedby": described_by,
            class,
            transition: no_transition,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-instant": instant,
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: mounted,
            ..attributes,
            {children}
        }
        FocusGuard {}
    }
}

/// An arrow that points from the popup to its anchor, as Base UI's
/// `Popover.Arrow`.
#[component]
pub fn PopoverArrow(
    /// The arrow's classes.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
    let context = use_popover();
    let anchored = use_positioner().anchored;
    let is_open = context.is_open();
    let uncentered = presence_attribute(anchored.arrow_uncentered());
    rsx! {
        div {
            "data-ndekoui-arrow": anchored.arrow_mark(),
            onmounted: move |event| anchored.on_arrow_mounted(event),
            style: anchored.arrow_style(),
            top: anchored.arrow_top(),
            left: anchored.arrow_left(),
            "aria-hidden": TRUE,
            class,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-uncentered": uncentered,
            {children}
        }
    }
}

/// A heading that labels the popover, as Base UI's `Popover.Title`. Other
/// attributes reach the `<h2>`.
#[component]
pub fn PopoverTitle(
    /// The heading's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_popover();
    let id = use_id();
    let label = use_named_part(context.title_id, id);
    rsx! {
        h2 { id: label, class, ..attributes, {children} }
    }
}

/// A paragraph that describes the popover, as Base UI's
/// `Popover.Description`. Other attributes reach the `<p>`.
#[component]
pub fn PopoverDescription(
    /// The paragraph's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_popover();
    let id = use_id();
    let description = use_named_part(context.description_id, id);
    rsx! {
        p { id: description, class, ..attributes, {children} }
    }
}

/// Gives the popup the id of its title or description while the part is
/// drawn, and returns that id.
fn use_named_part(slot: Signal<Option<String>>, id: String) -> String {
    let named = id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut slot = slot;
        slot.set(Some(named.clone()));
    });
    use_drop(move || {
        let mut slot = slot;
        let written = slot.try_write();
        if let Ok(mut current) = written {
            *current = None;
        }
    });
    id
}

/// A button that closes the popover, as Base UI's `Popover.Close`. Other
/// attributes reach the `<button>`.
#[component]
pub fn PopoverClose(
    /// The button's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the button is disabled.
    #[props(default)]
    disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_popover();
    let mut last_pointer = use_signal(String::new);
    let pointer_down = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        last_pointer.set(pointer_type);
    };
    let key_down = move |_event: KeyboardEvent| {
        last_pointer.set(String::new());
    };
    let close = move |_event: MouseEvent| {
        let pointer_type = last_pointer.peek().clone();
        last_pointer.set(String::new());
        let is_virtual = pointer_type.is_empty();
        let close_event = CloseEvent::Pointer {
            pointer_type: &pointer_type,
            is_virtual,
        };
        let closed_with = close_interaction(close_event, None);
        let facts = ChangeFacts {
            closed_with,
            is_keyboard_click: is_virtual,
        };
        context.change(false, OpenChangeReason::ClosePress, facts, None);
    };
    rsx! {
        Button {
            class,
            disabled,
            onclick: close,
            onpointerdown: pointer_down,
            onkeydown: key_down,
            attributes,
            {children}
        }
    }
}

fn presence_attribute(is_set: bool) -> Option<&'static str> {
    is_set.then_some(PRESENT)
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}
