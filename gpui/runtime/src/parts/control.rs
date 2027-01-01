//! What the controls of `ui/` share: the attributes handed to their element, their focus, their
//! label, and what a handler can say about the event it receives.

use std::cell::{Cell, RefCell};
use std::panic::Location;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, ElementId, FocusHandle, Interactivity,
    IntoElement, KeyDownEvent, KeyboardButton, MouseButton, Pixels, Role, SharedString, Stateful,
    Subscription, Toggled, Window, canvas, div, px,
};

use ndekoui_core::Orientation;
use ndekoui_core::checkable::CheckableState;

use crate::callback::{Callback, EventHandler};
use crate::html::{PointerEvent, let_go, mouse_event};
use crate::labels::name_focus;
use crate::look::{Boxed, Look, Looked};
use crate::motion::{
    Carry, CubicBezier, MeasuredElement, Transition, TransitionPresence, use_measured_size,
    use_moving_value,
};
use crate::page;
use crate::state::{
    CopyValue, Provide, Signal, provide, runtime, try_use_context, use_effect, use_hook, use_signal,
};
use crate::text_field::FormEvent;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub prevents_default: bool,
    pub stops: bool,
}

thread_local! {
    static ASKED: Cell<Asked> = const { Cell::new(Asked { prevents_default: false, stops: false }) };
}

/// Called by a handler: the control does not do what it usually does with the event.
pub fn prevent_default() {
    let asked = ASKED.get();
    ASKED.set(Asked {
        prevents_default: true,
        ..asked
    });
}

/// Called by a handler: the elements around the control do not receive the event.
pub fn stop_propagation() {
    let asked = ASKED.get();
    ASKED.set(Asked {
        stops: true,
        ..asked
    });
}

/// Runs a handler and tells what it asked for.
pub fn asked_by(work: impl FnOnce()) -> Asked {
    let outer = ASKED.replace(Asked::default());
    work();
    ASKED.replace(outer)
}

/// Runs a handler during an event of GPUI and does what it asked for.
pub fn handle(window: &mut Window, cx: &mut App, work: impl FnOnce()) -> Asked {
    let asked = asked_by(work);
    if asked.prevents_default {
        window.prevent_default();
    }
    if asked.stops {
        cx.stop_propagation();
    }
    asked
}

/// What the caller of a component gives to its element, beside the props of the component.
pub struct Attributes {
    slot: &'static str,
    element: Stateful<Div>,
    marks: Vec<(SharedString, bool)>,
    name: Option<SharedString>,
    label: Option<SharedString>,
    role: Option<Role>,
    tab_index: Option<i32>,
    is_hidden: bool,
}

impl Attributes {
    pub fn new(slot: &'static str) -> Self {
        Self {
            slot,
            element: div().id(slot),
            marks: Vec::new(),
            name: None,
            label: None,
            role: None,
            tab_index: None,
            is_hidden: false,
        }
    }

    /// `aria-hidden`: nothing of the element is spoken.
    pub fn hide(&mut self, is_hidden: bool) {
        self.is_hidden = is_hidden;
    }

    pub fn interactivity(&mut self) -> &mut Interactivity {
        self.element.interactivity()
    }

    pub fn mark(&mut self, name: SharedString, is_on: bool) {
        self.marks.push((name, is_on));
    }

    pub fn is_marked(&self, name: &str) -> bool {
        let last = self.marks.iter().rev().find(|(mark, _)| mark == name);
        last.is_some_and(|(_, is_on)| *is_on)
    }

    pub fn change(&mut self, change: impl FnOnce(Stateful<Div>) -> Stateful<Div>) {
        let element = std::mem::replace(&mut self.element, div().id("taken"));
        self.element = change(element);
    }

    pub fn set_name(&mut self, name: SharedString) {
        self.name = Some(name);
    }

    pub fn name(&self) -> Option<SharedString> {
        self.name.clone()
    }

    /// What leads to the element from elsewhere: its id and the data names it carries.
    pub fn names(&self) -> Vec<SharedString> {
        let carried = self.marks.iter().filter(|(_, is_on)| *is_on);
        let marks = carried.map(|(name, _)| name.clone());
        self.name.clone().into_iter().chain(marks).collect()
    }

    pub fn set_label(&mut self, label: SharedString) {
        self.label = Some(label);
    }

    pub fn label(&self) -> Option<SharedString> {
        self.label.clone()
    }

    /// The name of the component, unless its caller wrote one.
    pub fn set_default_label(&mut self, label: Option<SharedString>) {
        let chosen = self.label.take();
        self.label = chosen.or(label);
    }

    pub fn set_role(&mut self, role: Role) {
        self.role = Some(role);
    }

    /// The role of the component, unless its caller chose one.
    pub fn set_default_role(&mut self, role: Role) {
        self.role.get_or_insert(role);
    }

    pub fn chosen_role(&self) -> Option<Role> {
        self.role
    }

    /// Something inside the element speaks for it: its own role and name are left out.
    pub fn silent(self) -> Self {
        Self {
            role: None,
            label: None,
            ..self
        }
    }

    pub fn set_tab_index(&mut self, tab_index: i32) {
        self.tab_index = Some(tab_index);
    }

    pub fn has_tab_index(&self) -> bool {
        self.tab_index.is_some()
    }

    /// The focus of a control with these attributes. Its id leads to it from `focus_handle_of`. A
    /// negative index leaves the tab order, as in HTML.
    #[track_caller]
    pub fn focus_of(
        &self,
        window: &mut Window,
        cx: &mut App,
        focus: &FocusHandle,
        is_in_order: bool,
    ) -> FocusHandle {
        if let Some(name) = self.name() {
            name_focus(window, cx, name, focus);
        }
        let carried = self.marks.iter().filter(|(_, is_on)| *is_on);
        for (mark, _) in carried {
            page::name_focus(mark.clone(), focus);
        }
        let tab_index = self.tab_index.unwrap_or(0);
        let is_stop = is_in_order && tab_index >= 0;
        let index = tab_index.max(0);
        let focus = focus.clone();
        let focus = focus.tab_index(index as isize);
        focus.tab_stop(is_stop)
    }

    pub fn draw(self, look: Look) -> Boxed {
        let slot = format!("slot={}", self.slot);
        let mut element = self.element.look(look).data(slot, true);
        let is_spoken = !self.is_hidden;
        if let Some(role) = self.role.filter(|_| is_spoken) {
            element = element.role(role);
        }
        if let Some(label) = self.label.filter(|_| is_spoken) {
            element = element.aria_label(label);
        }
        for (name, is_on) in self.marks {
            element = element.data(name, is_on);
        }
        element
    }
}

/// The builders of a component whose struct has a field `attributes: Attributes`: `.id(..)`,
/// `.data(..)`, the `aria_*` states, and every method of GPUI's interactive elements.
#[macro_export]
macro_rules! attributes {
    ($name:ty) => {
        #[allow(dead_code)]
        impl $name {
            pub fn id(mut self, id: impl Into<$crate::gpui::SharedString>) -> Self {
                use $crate::gpui::StatefulInteractiveElement as _;
                let id = id.into();
                self.attributes.set_name(id.clone());
                self.attributes
                    .change(|element| element.accessibility_id(id));
                self
            }

            pub fn data(
                mut self,
                name: impl Into<$crate::gpui::SharedString>,
                is_on: bool,
            ) -> Self {
                self.attributes.mark(name.into(), is_on);
                self
            }

            /// The attributes that another component received for this one.
            pub fn attributes(mut self, attributes: $crate::control::Attributes) -> Self {
                self.attributes = attributes;
                self
            }

            pub fn role(mut self, role: $crate::gpui::Role) -> Self {
                self.attributes.set_role(role);
                self
            }

            pub fn aria_label(mut self, label: impl Into<$crate::gpui::SharedString>) -> Self {
                self.attributes.set_label(label.into());
                self
            }

            pub fn tabindex(mut self, tab_index: i32) -> Self {
                self.attributes.set_tab_index(tab_index);
                self
            }

            pub fn title(mut self, title: impl Into<$crate::gpui::SharedString>) -> Self {
                use $crate::gpui::StatefulInteractiveElement as _;
                let title = title.into();
                self.attributes
                    .change(|element| element.aria_description(title));
                self
            }

            pub fn aria_expanded(mut self, is_expanded: bool) -> Self {
                use $crate::gpui::StatefulInteractiveElement as _;
                self.attributes.mark("aria-expanded".into(), is_expanded);
                self.attributes
                    .change(|element| element.aria_expanded(is_expanded));
                self
            }

            pub fn aria_pressed(mut self, is_pressed: bool) -> Self {
                use $crate::gpui::StatefulInteractiveElement as _;
                self.attributes.mark("aria-pressed".into(), is_pressed);
                self.attributes
                    .change(|element| element.aria_toggled(is_pressed.into()));
                self
            }

            pub fn aria_checked(mut self, is_checked: bool) -> Self {
                use $crate::gpui::StatefulInteractiveElement as _;
                self.attributes.mark("aria-checked".into(), is_checked);
                self.attributes
                    .change(|element| element.aria_toggled(is_checked.into()));
                self
            }

            pub fn aria_selected(mut self, is_selected: bool) -> Self {
                use $crate::gpui::StatefulInteractiveElement as _;
                self.attributes.mark("aria-selected".into(), is_selected);
                self.attributes
                    .change(|element| element.aria_selected(is_selected));
                self
            }

            pub fn aria_hidden(mut self, is_hidden: bool) -> Self {
                self.attributes.hide(is_hidden);
                self
            }

            pub fn aria_busy(self, is_busy: bool) -> Self {
                self.data("aria-busy", is_busy)
            }

            pub fn aria_disabled(self, is_disabled: bool) -> Self {
                self.data("aria-disabled", is_disabled)
            }

            pub fn aria_invalid(self, is_invalid: bool) -> Self {
                self.data("aria-invalid", is_invalid)
            }

            pub fn aria_haspopup(self, popup: impl std::fmt::Display) -> Self {
                self.data("aria-haspopup", true)
                    .data(format!("aria-haspopup={popup}"), true)
            }

            pub fn aria_current(self, current: impl std::fmt::Display) -> Self {
                self.data("aria-current", true)
                    .data(format!("aria-current={current}"), true)
            }
        }

        impl $crate::gpui::InteractiveElement for $name {
            fn interactivity(&mut self) -> &mut $crate::gpui::Interactivity {
                self.attributes.interactivity()
            }
        }

        impl $crate::gpui::StatefulInteractiveElement for $name {}
    };
}

/// `Default` for a component whose `new()` takes nothing. Its key is where it is asked for.
#[macro_export]
macro_rules! default_new {
    ([$($generics:tt)*] $name:ty) => {
        impl<$($generics)*> Default for $name {
            #[track_caller]
            fn default() -> Self {
                Self::new()
            }
        }
    };
    ($name:ty) => {
        $crate::default_new!([] $name);
    };
}

/// Declares a component of `ui/`: its struct, `new()`, `.key(..)`, `.look(..)`, its children, one
/// builder per prop, and the builders of [`attributes!`]. `props` have a default, `options` and
/// `texts` are optional, `events` are optional handlers, `numbers` are optional HTML numbers. The text after `as` is its element
/// id, and its `data-slot` for the looks around.
#[macro_export]
macro_rules! control {
    (
        $(#[$meta:meta])*
        $name:ident as $id:literal {
            $(props { $($prop:ident: $kind:ty = $default:expr),* $(,)? })?
            $(options { $($option:ident: $given:ty),* $(,)? })?
            $(texts { $($text:ident),* $(,)? })?
            $(events { $($event:ident($argument:ty)),* $(,)? })?
            $(numbers { $($number:ident),* $(,)? })?
        }
    ) => {
        $(#[$meta])*
        #[allow(dead_code)]
        pub struct $name {
            key: $crate::component::Key,
            look: $crate::look::Look,
            attributes: $crate::control::Attributes,
            children: Vec<$crate::gpui::AnyElement>,
            $($($prop: $kind,)*)?
            $($($option: Option<$given>,)*)?
            $($($text: Option<$crate::gpui::SharedString>,)*)?
            $($($event: Option<$crate::Callback<$argument>>,)*)?
            $($($number: Option<f64>,)*)?
        }

        $crate::component!($name);
        $crate::attributes!($name);
        $crate::default_new!($name);

        #[allow(dead_code)]
        impl $name {
            #[track_caller]
            pub fn new() -> Self {
                Self {
                    key: $crate::component::Key::here(),
                    look: $crate::look::Look::new(),
                    attributes: $crate::control::Attributes::new($id),
                    children: Vec::new(),
                    $($($prop: $default,)*)?
                    $($($option: None,)*)?
                    $($($text: None,)*)?
                    $($($event: None,)*)?
                    $($($number: None,)*)?
                }
            }

            pub fn look(mut self, look: $crate::look::Look) -> Self {
                self.look = look;
                self
            }

            $($(
                pub fn $prop(mut self, $prop: $kind) -> Self {
                    self.$prop = $prop;
                    self
                }
            )*)?

            $($(
                pub fn $option(mut self, $option: $given) -> Self {
                    self.$option = Some($option);
                    self
                }
            )*)?

            $($(
                pub fn $text(mut self, $text: impl Into<$crate::gpui::SharedString>) -> Self {
                    self.$text = Some($text.into());
                    self
                }
            )*)?

            $($(
                pub fn $event(mut self, $event: impl Fn($argument) + 'static) -> Self {
                    self.$event = Some($crate::Callback::new($event));
                    self
                }
            )*)?

            $($(
                /// Takes a number, or a text that holds one, as an HTML attribute does.
                pub fn $number(mut self, $number: impl ToString) -> Self {
                    self.$number = $number.to_string().parse().ok();
                    self
                }
            )*)?
        }

        impl $crate::gpui::ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = $crate::gpui::AnyElement>) {
                self.children.extend(elements);
            }
        }
    };
}

/// What makes an element answer to a press: a click, and Enter or Space when it has the focus.
pub struct Pressable {
    pub focus: FocusHandle,
    pub is_disabled: bool,
    pub is_focusable_when_disabled: bool,
}

/// Enter belongs to the focused control, not to the default action of the dialog around it.
fn claim_enter(event: &KeyDownEvent, window: &mut Window, _: &mut App) {
    let is_enter = event.keystroke.key == "enter";
    let has_modifier = event.keystroke.modifiers.modified();
    if is_enter && !has_modifier {
        window.prevent_default();
    }
}

impl Pressable {
    /// GPUI presses the focused element once, when Enter or Space is released.
    pub fn press(
        self,
        element: Boxed,
        window: &Window,
        on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Boxed {
        let is_enabled = !self.is_disabled;
        // A control that its own press disables keeps the focus, so that Tab can leave it.
        let keeps_focus = self.focus.is_focused(window);
        let takes_focus = is_enabled || self.is_focusable_when_disabled || keeps_focus;
        element
            .data("disabled", self.is_disabled)
            .when(takes_focus, |element| element.track_focus(&self.focus))
            .when(is_enabled, |element| {
                element.on_key_down(claim_enter).on_click(on_press)
            })
    }
}

/// One focus handle for the life of the component.
#[track_caller]
pub fn use_focus_handle(window: &mut Window, cx: &mut App) -> FocusHandle {
    let place = ElementId::from(Location::caller());
    let held = window.use_keyed_state(place, cx, |_, cx| cx.focus_handle());
    held.read(cx).clone()
}

#[derive(Clone, Default)]
pub struct FocusEvents {
    pub on_focus: Option<EventHandler>,
    pub on_blur: Option<EventHandler>,
    /// Called once, after the first draw.
    pub on_mounted: Option<EventHandler<FocusHandle>>,
}

struct HeldEvents {
    latest: Rc<RefCell<FocusEvents>>,
    _entering: Subscription,
    _leaving: Subscription,
}

impl HeldEvents {
    fn new(focus: &FocusHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let latest = Rc::new(RefCell::new(FocusEvents::default()));
        let entered = latest.clone();
        let entering = window.on_focus_in(focus, cx, move |window, cx| {
            let on_focus = entered.borrow().on_focus.clone();
            if let Some(on_focus) = on_focus {
                handle(window, cx, || on_focus.call(()));
            }
        });
        let left = latest.clone();
        let leaving = window.on_focus_out(focus, cx, move |_, window, cx| {
            let on_blur = left.borrow().on_blur.clone();
            if let Some(on_blur) = on_blur {
                handle(window, cx, || on_blur.call(()));
            }
        });
        Self {
            latest,
            _entering: entering,
            _leaving: leaving,
        }
    }
}

#[track_caller]
pub fn use_focus_events(
    window: &mut Window,
    cx: &mut App,
    focus: &FocusHandle,
    events: FocusEvents,
) {
    let on_mounted = events.on_mounted.clone();
    let place = ElementId::from(Location::caller());
    let held = window.use_keyed_state(place, cx, |window, cx| HeldEvents::new(focus, window, cx));
    held.read(cx).latest.replace(events);
    let is_told = use_hook(window, cx, || CopyValue::new(false));
    let mounted = focus.clone();
    use_effect(window, cx, move || {
        let was_told = *is_told.peek();
        if was_told {
            return;
        }
        is_told.set(true);
        if let Some(on_mounted) = &on_mounted {
            on_mounted.call(mounted.clone());
        }
    });
}

type LatestKeys = Rc<RefCell<Option<EventHandler<KeyDownEvent>>>>;

struct HeldKeys {
    latest: LatestKeys,
    _keys: Subscription,
}

/// The keys of a text field before the field reads them: it binds Enter, Escape and the arrows
/// itself, so a plain listener never sees them. `prevent_default()` keeps the key from the field.
#[track_caller]
pub fn use_keys_before(
    window: &mut Window,
    cx: &mut App,
    focus: &FocusHandle,
    on_key_down: Option<EventHandler<KeyDownEvent>>,
) {
    let place = ElementId::from(Location::caller());
    let focus = focus.clone();
    let held = window.use_keyed_state(place, cx, |_, cx| {
        let latest = LatestKeys::default();
        let heard = latest.clone();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let is_focused = focus.is_focused(window);
            let on_key_down = heard.borrow().clone();
            let Some(on_key_down) = on_key_down.filter(|_| is_focused) else {
                return;
            };
            let pressed = KeyDownEvent {
                keystroke: event.keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            };
            let asked = asked_by(|| on_key_down.call(pressed));
            if asked.prevents_default {
                cx.stop_propagation();
            }
        });
        HeldKeys {
            latest,
            _keys: keys,
        }
    });
    held.read(cx).latest.replace(on_key_down);
}

/// Moves the focus from a handler, an effect or a task, which have no window at hand.
pub fn focus(target: &FocusHandle) {
    let Some(window) = runtime::current_window() else {
        return;
    };
    let target = target.clone();
    let mut app = runtime::app();
    let moving = async move {
        let _ = window.update(&mut app, |_, window, cx| target.focus(window, cx));
    };
    runtime::executor().spawn(moving).detach();
}

/// The form around a control: Enter in a field and a submit button call it.
#[derive(Clone)]
pub struct Form {
    on_submit: EventHandler,
}

impl Form {
    pub fn submit(&self) {
        self.on_submit.call(());
    }
}

/// What `form { onsubmit }` becomes.
pub fn form(on_submit: impl Fn(FormEvent) + 'static, child: impl IntoElement) -> Provide {
    let form = Form {
        on_submit: EventHandler::new(move |()| on_submit(FormEvent::default())),
    };
    provide(form, child)
}

/// What a press on a label does to its control.
pub type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// What ties a label to the control beside it or inside it: a `Field` provides one, and so does
/// what `label { .. }` becomes around a control.
#[derive(Clone, Copy)]
pub struct LabelScope {
    act: CopyValue<Option<Act>>,
    text: Signal<Option<SharedString>>,
}

impl LabelScope {
    pub fn press(self, window: &mut Window, cx: &mut App) {
        let act = self.act.peek().clone();
        if let Some(act) = act {
            act(window, cx);
        }
    }

    /// The words of the label, which are the spoken name of the control.
    pub fn set_text(self, text: Option<SharedString>) {
        let is_same = *self.text.peek() == text;
        if !is_same {
            self.text.set(text);
        }
    }
}

#[track_caller]
pub fn use_label_scope(window: &mut Window, cx: &mut App) -> LabelScope {
    let act = use_hook(window, cx, || CopyValue::new(None));
    let text = use_signal(window, cx, || None);
    LabelScope { act, text }
}

/// A control tells the label around it what a press does, and reads its name there.
pub fn name_from_label(window: &mut Window, cx: &mut App, act: Act) -> Option<SharedString> {
    let scope = try_use_context::<LabelScope>(window, cx)?;
    scope.act.set(Some(act));
    scope.text.get()
}

/// The words written in a label, in its boxes too.
pub fn text_of(children: &mut [AnyElement]) -> Option<SharedString> {
    let mut words = Vec::new();
    for child in children {
        if let Some(text) = child.downcast_mut::<SharedString>() {
            words.push(text.to_string());
            continue;
        }
        if let Some(text) = child.downcast_mut::<&'static str>() {
            words.push((*text).to_string());
            continue;
        }
        let inside = child.downcast_mut::<Boxed>();
        let text = inside.and_then(|inside| text_of(inside.written_children()));
        if let Some(text) = text {
            words.push(text.to_string());
        }
    }
    let has_words = !words.is_empty();
    has_words.then(|| SharedString::from(words.join(" ")))
}

/// A value that the caller holds, or that the component keeps when the caller does not.
pub struct Held<T: 'static> {
    value: Signal<T>,
    is_given: CopyValue<bool>,
    on_change: CopyValue<Option<Callback<T>>>,
}

impl<T: 'static> Clone for Held<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Held<T> {}

#[track_caller]
pub fn use_held<T: Clone + PartialEq + 'static>(
    window: &mut Window,
    cx: &mut App,
    given: Option<T>,
    first: impl FnOnce() -> T,
    on_change: Option<Callback<T>>,
) -> Held<T> {
    let starting = given.clone();
    let held = Held {
        value: use_signal(window, cx, || starting.unwrap_or_else(first)),
        is_given: use_hook(window, cx, || CopyValue::new(false)),
        on_change: use_hook(window, cx, || CopyValue::new(None)),
    };
    held.is_given.set(given.is_some());
    held.on_change.set(on_change);
    if let Some(given) = given {
        held.show(given);
    }
    held
}

impl<T: Clone + PartialEq + 'static> Held<T> {
    pub fn get(self) -> T {
        self.value.get()
    }

    pub fn peek(self) -> T {
        self.value.peek().clone()
    }

    fn show(self, next: T) {
        let is_same = *self.value.peek() == next;
        if !is_same {
            self.value.set(next);
        }
    }

    /// The caller is told, and keeps the last word on a value that it holds.
    pub fn change(self, next: T) {
        let is_given = *self.is_given.peek();
        if !is_given {
            self.show(next.clone());
        }
        let on_change = self.on_change.peek().clone();
        if let Some(on_change) = on_change {
            on_change.call(next);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrows {
    Horizontal,
    Vertical,
    Both,
}

impl From<Orientation> for Arrows {
    fn from(orientation: Orientation) -> Self {
        match orientation {
            Orientation::Horizontal => Self::Horizontal,
            Orientation::Vertical => Self::Vertical,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Before,
    After,
    First,
    Last,
}

impl Arrows {
    fn step(self, key: &str) -> Option<Step> {
        let is_horizontal = self != Self::Vertical;
        let is_vertical = self != Self::Horizontal;
        match key {
            "left" if is_horizontal => Some(Step::Before),
            "right" if is_horizontal => Some(Step::After),
            "up" if is_vertical => Some(Step::Before),
            "down" if is_vertical => Some(Step::After),
            "home" => Some(Step::First),
            "end" => Some(Step::Last),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct Stop {
    pub value: SharedString,
    pub focus: FocusHandle,
    is_disabled: bool,
}

/// A row of controls with one tab stop, where the arrows, Home and End move the focus. `gpui_base`
/// has this inside its own tabs and radios only.
#[derive(Clone, Copy)]
pub struct Roving {
    /// Filled by the items while they are drawn, in their order.
    stops: CopyValue<Vec<Stop>>,
    drawn_before: CopyValue<Vec<Stop>>,
    arrows: CopyValue<Arrows>,
    loops: CopyValue<bool>,
}

#[track_caller]
pub fn use_roving(window: &mut Window, cx: &mut App, arrows: Arrows, loops: bool) -> Roving {
    let roving = Roving {
        stops: use_hook(window, cx, || CopyValue::new(Vec::new())),
        drawn_before: use_hook(window, cx, || CopyValue::new(Vec::new())),
        arrows: use_hook(window, cx, || CopyValue::new(arrows)),
        loops: use_hook(window, cx, || CopyValue::new(loops)),
    };
    let last_draw = roving.stops.with_mut(std::mem::take);
    roving.drawn_before.set(last_draw);
    roving.arrows.set(arrows);
    roving.loops.set(loops);
    roving
}

impl Roving {
    /// An item enters the row and learns whether Tab stops on it.
    pub fn join(
        self,
        window: &Window,
        value: &SharedString,
        focus: &FocusHandle,
        is_disabled: bool,
        chosen: Option<&SharedString>,
    ) -> bool {
        let is_stop = self.is_stop(window, value, is_disabled, chosen);
        let stop = Stop {
            value: value.clone(),
            focus: focus.clone(),
            is_disabled,
        };
        // A box that is measured draws its items twice: the second draw takes the same place.
        let place = self.place_of(value);
        self.stops.with_mut(|stops| {
            let is_known = place < stops.len();
            if is_known {
                stops[place] = stop;
            } else {
                stops.push(stop);
            }
        });
        is_stop
    }

    fn is_stop(
        self,
        window: &Window,
        value: &SharedString,
        is_disabled: bool,
        chosen: Option<&SharedString>,
    ) -> bool {
        let known = self.drawn_before.peek();
        let focused = known.iter().find(|stop| stop.focus.is_focused(window));
        if let Some(focused) = focused {
            return focused.value == *value;
        }
        let is_first_draw = known.is_empty();
        let has_choice = known
            .iter()
            .filter(|stop| !stop.is_disabled)
            .any(|stop| Some(&stop.value) == chosen);
        let choice = chosen.filter(|_| is_first_draw || has_choice);
        if let Some(choice) = choice {
            return choice == value;
        }
        let place = self.place_of(value);
        let stops = self.stops.peek();
        let has_one_before = stops[..place].iter().any(|stop| !stop.is_disabled);
        !is_disabled && !has_one_before
    }

    /// The place of an item in the row: after the others when it is new.
    fn place_of(self, value: &SharedString) -> usize {
        let stops = self.stops.peek();
        let known = stops.iter().position(|stop| stop.value == *value);
        known.unwrap_or(stops.len())
    }

    /// The first item that can be chosen, once the row has been drawn.
    pub fn first(self) -> Option<SharedString> {
        let stops = self.stops.peek();
        let first = stops.iter().find(|stop| !stop.is_disabled);
        first.map(|stop| stop.value.clone())
    }

    pub fn can_choose(self, value: &SharedString) -> bool {
        let stops = self.stops.peek();
        stops
            .iter()
            .filter(|stop| !stop.is_disabled)
            .any(|stop| stop.value == *value)
    }

    /// Moves the focus from `value`, and gives the item that has it now.
    pub fn press(
        self,
        event: &KeyDownEvent,
        value: &SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Stop> {
        let has_modifier = event.keystroke.modifiers.modified();
        if has_modifier {
            return None;
        }
        let arrows = *self.arrows.peek();
        let step = arrows.step(&event.keystroke.key)?;
        let next = self.stop_after(value, step)?;
        window.prevent_default();
        cx.stop_propagation();
        next.focus.focus(window, cx);
        Some(next)
    }

    fn stop_after(self, value: &SharedString, step: Step) -> Option<Stop> {
        let stops = self.stops.peek();
        let loops = *self.loops.peek();
        let is_reachable = |stop: &&Stop| !stop.is_disabled;
        let place = stops.iter().position(|stop| stop.value == *value)?;
        let (before, after) = stops.split_at(place);
        let after = &after[1..];
        let first = stops.iter().find(is_reachable);
        let last = stops.iter().rev().find(is_reachable);
        let next = match step {
            Step::First => first,
            Step::Last => last,
            Step::After => {
                let near = after.iter().find(is_reachable);
                near.or(first.filter(|_| loops))
            }
            Step::Before => {
                let near = before.iter().rev().find(is_reachable);
                near.or(last.filter(|_| loops))
            }
        };
        next.cloned()
    }
}

/// The pointer and key handlers that a caller puts on a button.
#[derive(Default)]
pub struct PressEvents {
    pub on_mouse_down: Option<EventHandler<ClickEvent>>,
    pub on_pointer_down: Option<EventHandler<PointerEvent>>,
    pub on_pointer_up: Option<EventHandler<PointerEvent>>,
    pub on_pointer_leave: Option<EventHandler>,
    pub on_context_menu: Option<EventHandler<ClickEvent>>,
    pub on_key_down: Option<EventHandler<KeyDownEvent>>,
    pub on_key_up: Option<EventHandler<KeyDownEvent>>,
}

fn with_button(element: Boxed, button: MouseButton, on_down: EventHandler<ClickEvent>) -> Boxed {
    element.on_mouse_down(button, move |event, window, cx| {
        let event = mouse_event(event.position, event.button, event.modifiers);
        handle(window, cx, || on_down.call(event));
    })
}

impl PressEvents {
    /// A disabled button hears no press and no key.
    pub fn unless(self, is_disabled: bool) -> Self {
        if !is_disabled {
            return self;
        }
        Self {
            on_mouse_down: None,
            on_pointer_down: None,
            on_key_down: None,
            on_key_up: None,
            ..self
        }
    }

    /// The keys of the caller run before the press: `prevent_default()` on Enter keeps the button
    /// unpressed.
    pub fn hear(self, element: Boxed) -> Boxed {
        element
            .when_some(self.on_pointer_down, |element, on_down| {
                element.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    let event = PointerEvent::pressed(event);
                    handle(window, cx, || on_down.call(event));
                })
            })
            .when_some(self.on_mouse_down, |element, on_down| {
                with_button(element, MouseButton::Left, on_down)
            })
            .when_some(self.on_context_menu, |element, on_down| {
                with_button(element, MouseButton::Right, on_down)
            })
            .when_some(self.on_pointer_up, |element, on_up| {
                element.on_mouse_up(MouseButton::Left, move |event, window, cx| {
                    let event = PointerEvent::released(event);
                    handle(window, cx, || on_up.call(event));
                })
            })
            .when_some(self.on_pointer_leave, |element, on_leave| {
                element.on_hover(move |is_over, window, cx| {
                    let has_left = !*is_over;
                    if has_left {
                        handle(window, cx, || on_leave.call(()));
                    }
                })
            })
            .when_some(self.on_key_down, |element, on_key_down| {
                element.capture_key_down(move |event, window, cx| {
                    handle(window, cx, || on_key_down.call(event.clone()));
                })
            })
            .when_some(self.on_key_up, |element, on_key_up| {
                element.capture_key_up(move |event, window, cx| {
                    handle(window, cx, || on_key_up.call(let_go(event)));
                })
            })
    }
}

/// The marks and the spoken state of a checkbox, a switch or a radio.
pub fn mark_checkable(element: Boxed, state: CheckableState) -> Boxed {
    let is_mixed = state.indeterminate;
    let is_checked = state.checked && !is_mixed;
    let is_unchecked = !state.checked && !is_mixed;
    let mut toggled = Toggled::from(state.checked);
    if is_mixed {
        toggled = Toggled::Mixed;
    }
    element
        .aria_toggled(toggled)
        .data("checked", is_checked)
        .data("unchecked", is_unchecked)
        .data("indeterminate", is_mixed)
        .data("disabled", state.disabled)
        .data("readonly", state.read_only)
        .data("required", state.required)
}

pub fn is_enter_press(event: &ClickEvent) -> bool {
    let ClickEvent::Keyboard(press) = event else {
        return false;
    };
    press.button == KeyboardButton::Enter
}

/// A move of CSS is written as a starting look only when something opens, never on the first draw
/// of what was open from the start.
pub fn entering(presence: TransitionPresence, look: Look, from: impl FnOnce(Look) -> Look) -> Look {
    let is_opening = presence.starting_style();
    if is_opening {
        return look.starting(from);
    }
    look
}

type Measured = Signal<Option<Bounds<Pixels>>>;

/// Where the chosen item of a row stands in it, for the plate that slides behind it.
#[derive(Clone, Copy)]
pub struct Place {
    row: Measured,
    item: Measured,
}

#[track_caller]
pub fn use_place(window: &mut Window, cx: &mut App) -> Place {
    Place {
        row: use_signal(window, cx, || None),
        item: use_signal(window, cx, || None),
    }
}

/// A child without a size of its own that tells the box of its parent.
fn measure(into: Measured) -> AnyElement {
    let report = move |bounds: Bounds<Pixels>, _: &mut Window, _: &mut App| {
        let is_same = *into.peek() == Some(bounds);
        if !is_same {
            into.set(Some(bounds));
        }
    };
    let watcher = canvas(report, |_, (), _, _| {}).absolute().inset_0();
    watcher.into_any_element()
}

impl Place {
    /// The first child of the row.
    pub fn of_row(self) -> AnyElement {
        measure(self.row)
    }

    /// A child of the chosen item.
    pub fn of_item(self) -> AnyElement {
        measure(self.item)
    }

    pub fn in_row(self) -> Option<Bounds<Pixels>> {
        let row = self.row.get()?;
        let item = self.item.get()?;
        Some(Bounds {
            origin: item.origin - row.origin,
            size: item.size,
        })
    }
}

/// A label around a control hears the presses on the control too: the control keeps them.
pub fn is_in_label(window: &mut Window, cx: &mut App) -> bool {
    try_use_context::<LabelScope>(window, cx).is_some()
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const UNFOLD: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

/// A panel that opens and closes on its height.
pub struct Unfolding {
    /// The panel is drawn until it has closed.
    pub is_mounted: bool,
    measured: MeasuredElement,
    /// None once it is open: the panel then follows its content.
    height: Option<f64>,
}

#[track_caller]
pub fn use_unfolding(window: &mut Window, cx: &mut App, is_open: bool) -> Unfolding {
    let measured = use_measured_size(window, cx);
    let is_moving = use_hook(window, cx, || CopyValue::new(false));
    let was_open = use_hook(window, cx, || CopyValue::new(is_open));
    let has_changed = *was_open.peek() != is_open;
    if has_changed {
        was_open.set(is_open);
        is_moving.set(true);
    }
    let size = measured.size();
    let content = size.map(|size| size.height).filter(|_| is_open);
    let target = content.unwrap_or(0.0);
    let is_animated = *is_moving.peek() && !cx.reduce_motion();
    let mut transition = Transition::Instant;
    if is_animated {
        transition = UNFOLD;
    }
    let height = use_moving_value(window, cx, target, &transition, 0.0);
    let is_measured = size.is_some() || !is_open;
    let has_arrived = is_measured && height == target;
    if has_arrived {
        is_moving.set(false);
    }
    let is_moving = *is_moving.peek();
    Unfolding {
        is_mounted: is_open || is_moving,
        measured,
        height: is_moving.then_some(height),
    }
}

impl Unfolding {
    /// The panel keeps its height while the box around it cuts it. `is_kept` keeps a closed panel
    /// in the tree, unseen.
    pub fn draw(self, panel: Boxed, is_kept: bool) -> AnyElement {
        let is_drawn = self.is_mounted || is_kept;
        if !is_drawn {
            return nothing();
        }
        let around = div()
            .id("unfolding")
            .look(Look::new().w_full().overflow_hidden())
            .when_some(self.height, |around, height| around.h(px(height as f32)))
            .when(!self.is_mounted, |around| around.hidden())
            .child(panel.carried(self.measured));
        around.into_any_element()
    }
}

/// What a component draws when it shows nothing. It takes no gap in the row around it.
pub fn nothing() -> AnyElement {
    div().hidden().into_any_element()
}

const OUTSIDE_ADDRESSES: [&str; 4] = ["https://", "http://", "mailto:", "tel:"];

/// A press on a link: an outside address opens in the browser. The others belong to the router
/// of the app, which listens to `on_click`.
pub fn follow(href: Option<&str>, cx: &mut App) {
    let Some(href) = href else {
        return;
    };
    let leaves_the_app = OUTSIDE_ADDRESSES
        .iter()
        .any(|start| href.starts_with(start));
    if leaves_the_app {
        cx.open_url(href);
    }
}
