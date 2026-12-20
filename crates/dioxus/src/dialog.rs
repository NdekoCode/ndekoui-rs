use dioxus::prelude::*;
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::popup::{CloseEvent, close_interaction, closed_attribute, open_attribute};

pub use ndekoui_core::popup::DescriptionElement;
pub use ndekoui_core::popup::InteractionType;

use crate::button::Button;
use crate::dismiss::{DismissOptions, Dismissal, OutsidePressFilter, use_dismiss};
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, RestoreFocus,
    default_popup_focus, use_focus_trap,
};
use crate::id::use_id;
use crate::motion::{TransitionPresence, use_transition_status};
use crate::portal::Portal;
use crate::scroll_lock::use_scroll_lock;

const DIALOG: &str = "dialog";
const ALERT_DIALOG: &str = "alertdialog";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const FALSE: &str = "false";
const PRESENT: &str = "";
const BACKDROP_STYLE: &str = "user-select:none;-webkit-user-select:none";
const INTERNAL_BACKDROP_STYLE: &str =
    "position:fixed;inset:0;user-select:none;-webkit-user-select:none";
const BACKDROP_SUFFIX: &str = "-backdrop";
const INTERNAL_BACKDROP_SUFFIX: &str = "-internal-backdrop";
const COMPOSITE_KEYS: [&str; 6] = [
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Home",
    "End",
];

#[derive(Clone, Copy)]
pub struct DialogContext {
    open: Memo<bool>,
    internal_open: Signal<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    disable_pointer_dismissal: bool,
    role: &'static str,
    popup_id: CopyValue<String>,
    title_id: Signal<Option<String>>,
    description_id: Signal<Option<String>>,
    popup_in_page: Signal<bool>,
    trigger: Signal<Option<String>>,
    triggers: Signal<Vec<String>>,
    transition: TransitionPresence,
    opened_with: Signal<Option<InteractionType>>,
    closed_with: Signal<Option<InteractionType>>,
    parent_nested_open: Option<Signal<u32>>,
    nested_open: Signal<u32>,
    initial_focus: CopyValue<Option<ChooseFocus>>,
}

type ChooseFocus = Callback<Option<InteractionType>, InitialFocusTarget>;

impl DialogContext {
    pub fn is_open(&self) -> bool {
        (self.open)()
    }

    pub fn set_open(&self, next: bool) {
        self.change(next, None);
    }

    fn change(&self, next: bool, closed_with: Option<InteractionType>) {
        let current = *self.open.peek();
        if current == next {
            return;
        }
        if !next {
            let mut closing = self.closed_with;
            closing.set(closed_with);
        }
        let handler = *self.on_open_change.peek();
        if let Some(handler) = handler {
            handler.call(next);
        }
        let mut internal_open = self.internal_open;
        internal_open.set(next);
    }

    fn popup_id(&self) -> String {
        self.popup_id.cloned()
    }

    fn backdrop_id(&self) -> String {
        let popup_id = self.popup_id();
        format!("{popup_id}{BACKDROP_SUFFIX}")
    }

    fn internal_backdrop_id(&self) -> String {
        let popup_id = self.popup_id();
        format!("{popup_id}{INTERNAL_BACKDROP_SUFFIX}")
    }

    fn shown_popup_id(&self) -> Option<String> {
        let is_in_page = (self.popup_in_page)();
        if !is_in_page {
            return None;
        }
        let popup_id = self.popup_id();
        Some(popup_id)
    }

    fn is_nested(&self) -> bool {
        self.parent_nested_open.is_some()
    }
}

#[derive(Clone, Copy)]
struct RootKind {
    disable_pointer_dismissal: bool,
    role: &'static str,
}

#[component]
pub fn DialogRoot(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] disable_pointer_dismissal: bool,
    children: Element,
) -> Element {
    let kind = RootKind {
        disable_pointer_dismissal,
        role: DIALOG,
    };
    use_dialog_root(open, default_open, on_open_change, kind);
    rsx! {
        {children}
    }
}

#[component]
pub fn AlertDialogRoot(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let kind = RootKind {
        disable_pointer_dismissal: true,
        role: ALERT_DIALOG,
    };
    use_dialog_root(open, default_open, on_open_change, kind);
    rsx! {
        {children}
    }
}

fn use_dialog_root(
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    kind: RootKind,
) {
    let parent = try_use_context::<DialogContext>();
    let internal_open = use_signal(|| default_open);
    let is_open = use_memo(use_reactive((&open,), move |(open,)| {
        controlled_or(open, internal_open)
    }));
    let transition = use_transition_status(is_open());
    let popup_id = use_id();
    let parent_nested_open = parent.map(|parent| parent.nested_open);
    let context = use_context_provider(|| DialogContext {
        open: is_open,
        internal_open,
        on_open_change: CopyValue::new(None),
        disable_pointer_dismissal: kind.disable_pointer_dismissal,
        role: kind.role,
        popup_id: CopyValue::new(popup_id),
        title_id: Signal::new(None),
        description_id: Signal::new(None),
        popup_in_page: Signal::new(false),
        trigger: Signal::new(None),
        triggers: Signal::new(Vec::new()),
        transition,
        opened_with: Signal::new(None),
        closed_with: Signal::new(None),
        parent_nested_open,
        nested_open: Signal::new(0),
        initial_focus: CopyValue::new(None),
    });
    let mut latest_handler = context.on_open_change;
    latest_handler.set(on_open_change);
    follow_dialog(context);
}

fn controlled_or(open: Option<bool>, internal_open: Signal<bool>) -> bool {
    match open {
        Some(open) => open,
        None => internal_open(),
    }
}

fn follow_dialog(context: DialogContext) {
    let is_open = context.is_open();
    let nested_open = (context.nested_open)();
    let is_topmost = nested_open == 0;
    let closes_on_press = is_topmost && !context.disable_pointer_dismissal;
    let shown_popup = context.shown_popup_id();
    let trigger_ids = context.triggers.read().clone();
    let backdrop_ids = vec![context.internal_backdrop_id(), context.backdrop_id()];
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        let close_event = dismissal.event.close_event();
        let closed_with = close_interaction(close_event, None);
        context.change(false, closed_with);
    });
    use_dismiss(DismissOptions {
        open: is_open,
        popup_id: shown_popup.clone(),
        trigger_ids,
        escape_key: is_topmost,
        outside_press: closes_on_press,
        outside_press_events: OutsidePressEvents::all(PressMode::Intentional),
        filter: OutsidePressFilter {
            primary_only: true,
            backdrop_ids: Some(backdrop_ids),
        },
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    use_scroll_lock(is_open);
    let chosen = use_callback(move |opened_with: Option<InteractionType>| {
        let popup_choice = context.initial_focus.cloned();
        let Some(popup_choice) = popup_choice else {
            return default_popup_focus(opened_with);
        };
        popup_choice.call(opened_with)
    });
    let is_mounted = context.transition.is_mounted();
    use_focus_trap(FocusTrapOptions {
        open: is_open,
        mounted: is_mounted,
        popup_id: shown_popup,
        trigger_id: (context.trigger)(),
        opened_with: (context.opened_with)(),
        closed_with: (context.closed_with)(),
        initial_focus: FocusOnOpen::Chosen(chosen),
        restore_focus: RestoreFocus::Popup,
        close_on_focus_out: !context.disable_pointer_dismissal,
        ..FocusTrapOptions::new()
    });
    use_effect(move || {
        let Some(mut parent_count) = context.parent_nested_open else {
            return;
        };
        let is_open = context.is_open();
        let own = (context.nested_open)();
        let count = above_count(is_open, own);
        parent_count.set(count);
    });
    use_drop(move || {
        let Some(mut parent_count) = context.parent_nested_open else {
            return;
        };
        let written = parent_count.try_write();
        if let Ok(mut count) = written {
            *count = 0;
        }
    });
    let forget = use_reactive((&is_mounted,), move |(is_mounted,)| {
        if is_mounted {
            return;
        }
        let mut popup_in_page = context.popup_in_page;
        popup_in_page.set(false);
        let mut nested = context.nested_open;
        nested.set(0);
    });
    use_effect(forget);
}

fn above_count(is_open: bool, own: u32) -> u32 {
    if is_open {
        return own + 1;
    }
    0
}

fn use_dialog() -> DialogContext {
    let context = try_use_context::<DialogContext>();
    context.expect("a dialog part is drawn inside DialogRoot or AlertDialogRoot")
}

#[component]
pub fn DialogTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let id = use_id();
    let mut last_pointer = use_signal(String::new);
    let registered = id.clone();
    use_effect(move || {
        let mut triggers = context.triggers;
        let id = registered.clone();
        triggers.write().push(id);
    });
    let removed = id.clone();
    use_drop(move || {
        let mut triggers = context.triggers;
        let written = triggers.try_write();
        if let Ok(mut triggers) = written {
            triggers.retain(|trigger| *trigger != removed);
        }
    });
    let active_trigger = (context.trigger)();
    let is_active = active_trigger.as_deref() == Some(id.as_str());
    let is_open = context.is_open();
    let opened_here = is_open && is_active;
    let expanded = bool_text(opened_here);
    let controls = opened_here.then(|| context.popup_id());
    let popup_open = open_attribute(opened_here);
    let pointer_down = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        last_pointer.set(pointer_type.clone());
        set_open_method(context, &pointer_type);
    };
    let key_down = move |_event: KeyboardEvent| {
        last_pointer.set(String::new());
    };
    let clicked = id.clone();
    let click = move |_event: MouseEvent| {
        let pointer_type = last_pointer.peek().clone();
        last_pointer.set(String::new());
        set_open_method(context, &pointer_type);
        let is_open = *context.open.peek();
        if is_open {
            return;
        }
        let mut trigger = context.trigger;
        trigger.set(Some(clicked.clone()));
        context.change(true, None);
    };
    rsx! {
        Button {
            class,
            disabled,
            onclick: click,
            onpointerdown: pointer_down,
            onkeydown: key_down,
            "data-base-ui-click-trigger": PRESENT,
            id,
            "aria-haspopup": DIALOG,
            "aria-expanded": expanded,
            "aria-controls": controls,
            "data-popup-open": popup_open,
            attributes,
            {children}
        }
    }
}

fn set_open_method(context: DialogContext, pointer_type: &str) {
    let is_open = *context.open.peek();
    if is_open {
        return;
    }
    let opened_with = interaction_of(pointer_type);
    let mut opening = context.opened_with;
    opening.set(opened_with);
}

fn interaction_of(pointer_type: &str) -> Option<InteractionType> {
    let is_from_key = pointer_type.is_empty();
    if is_from_key {
        return Some(InteractionType::Keyboard);
    }
    InteractionType::of_pointer_type(pointer_type)
}

#[component]
pub fn DialogPortal(children: Element) -> Element {
    let context = use_dialog();
    let is_mounted = context.transition.is_mounted();
    if !is_mounted {
        return rsx! {};
    }
    let is_open = context.is_open();
    let inert = closed_attribute(is_open);
    let internal_id = context.internal_backdrop_id();
    rsx! {
        Portal {
            div {
                id: internal_id,
                role: PRESENTATION,
                "data-base-ui-inert": PRESENT,
                "inert": inert,
                style: INTERNAL_BACKDROP_STYLE,
            }
            {children}
        }
    }
}

#[component]
pub fn DialogBackdrop(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_dialog();
    let is_nested = context.is_nested();
    if is_nested {
        return rsx! {};
    }
    let is_open = context.is_open();
    let open = open_attribute(is_open);
    let closed = closed_attribute(is_open);
    let transition = context.transition;
    let id = context.backdrop_id();
    rsx! {
        div {
            id,
            role: PRESENTATION,
            style: BACKDROP_STYLE,
            class,
            "data-open": open,
            "data-closed": closed,
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            ..attributes,
        }
    }
}

#[component]
pub fn DialogPopup(
    #[props(into)] class: Option<String>,
    initial_focus: Option<ChooseFocus>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let mut chosen_focus = context.initial_focus;
    chosen_focus.set(initial_focus);
    let id = context.popup_id();
    let labelled_by = (context.title_id)();
    let described_by = (context.description_id)();
    let is_open = context.is_open();
    let open = open_attribute(is_open);
    let closed = closed_attribute(is_open);
    let is_nested = context.is_nested();
    let nested = is_nested.then_some(PRESENT);
    let count = (context.nested_open)();
    let has_nested = count > 0;
    let nested_open = has_nested.then_some(PRESENT);
    let style = format!("--nested-dialogs:{count}");
    let transition = context.transition;
    let mounted = move |_event: MountedEvent| {
        transition.on_mounted();
        let mut popup_in_page = context.popup_in_page;
        popup_in_page.set(true);
    };
    let keep_composite_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_composite = COMPOSITE_KEYS.contains(&key.as_str());
        if is_composite {
            event.stop_propagation();
        }
    };
    rsx! {
        FocusGuard {}
        div {
            id,
            role: context.role,
            tabindex: -1,
            "data-base-ui-focusable": PRESENT,
            "aria-labelledby": labelled_by,
            "aria-describedby": described_by,
            style,
            class,
            "data-open": open,
            "data-closed": closed,
            "data-nested": nested,
            "data-nested-dialog-open": nested_open,
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: mounted,
            onkeydown: keep_composite_keys,
            ..attributes,
            {children}
        }
        FocusGuard {}
    }
}

#[component]
pub fn DialogTitle(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let id = use_id();
    let label = use_named_part(context.title_id, id.clone());
    rsx! {
        h2 { id: label, class, ..attributes, {children} }
    }
}

#[component]
pub fn DialogDescription(
    #[props(into)] class: Option<String>,
    #[props(default)] element: DescriptionElement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let id = use_id();
    let description = use_named_part(context.description_id, id.clone());
    let is_div = element == DescriptionElement::Div;
    if is_div {
        return rsx! {
            div { id: description, class, ..attributes, {children} }
        };
    }
    rsx! {
        p { id: description, class, ..attributes, {children} }
    }
}

fn use_named_part(slot: Signal<Option<String>>, id: String) -> String {
    let named = id.clone();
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

#[component]
pub fn DialogClose(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_dialog();
    let mut last_pointer = use_signal(String::new);
    let pointer_down = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        last_pointer.set(pointer_type);
    };
    let key_down = move |_event: KeyboardEvent| {
        last_pointer.set(String::new());
    };
    let close = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event);
        }
        let pointer_type = last_pointer.peek().clone();
        last_pointer.set(String::new());
        let is_virtual = pointer_type.is_empty();
        let close_event = CloseEvent::Pointer {
            pointer_type: &pointer_type,
            is_virtual,
        };
        let closed_with = close_interaction(close_event, None);
        context.change(false, closed_with);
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

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
}
