use std::sync::atomic::{AtomicU32, Ordering};

use js_sys::{Array, Promise, Reflect};
use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::tachys::html::attribute::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::composite::{CompositeOptions, CompositeOrientation};
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::navigation_menu::{
    DEFAULT_CLOSE_DELAY, DEFAULT_DELAY, OWNER_VISUALLY_HIDDEN_STYLE, PATIENT_CLICK_THRESHOLD,
    PressState, TRIGGER_IDENTIFIER, TriggerCorner, activation_direction, list_stops_key,
    opens_on_key, press_opens, returns_focus,
};
use ndekoui_core::popup::{closed_attribute, open_attribute};
use ndekoui_core::position::{DROPDOWN_COLLISION_AVOIDANCE, PositionerOptions};
use ndekoui_core::tabs::CssSize;
use ndekoui_core::transition_status::TransitionOptions;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Element, Event, FocusEvent, HtmlElement, Node, ResizeObserver};

pub use ndekoui_core::Orientation;
pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::navigation_menu::ActivationDirection;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{
    Align, AlignAvoidance, CollisionAvoidance, FallbackAxisSide, Side, SideAvoidance, Sides,
};

use crate::button::Button;
use crate::composite::{Composite, use_composite, use_composite_item};
use crate::dismiss::{DismissOptions, use_dismiss};
use crate::focus_trap::{
    FocusGuard, TabDirection, disable_focus_inside, enable_focus_inside, is_outside_event,
    tabbable_beside_focus,
};
use crate::hover_intent::{Hover, HoverOptions, HoverSettings, OpenedWith, use_hover_intent};
use crate::id::use_id;
use crate::listener::{BUBBLE, CAPTURE, Listener};
use crate::motion::{
    TransitionPresence, TransitionStatus, use_open_change_complete, use_transition_status_with,
};
use crate::portal::Portal;
use crate::position::{AnchorPosition, use_anchor_position};

const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const FALSE: &str = "false";
const PAGE: &str = "page";
const TOUCH: &str = "touch";
const LIST_SELECTOR: &str = "ul";
const TRIGGER_SELECTOR: &str = ":scope > [data-base-ui-navigation-menu-trigger]";
const DIRECTION: &str = "direction";
const RTL: &str = "rtl";
const POPUP_WIDTH: &str = "--popup-width";
const POPUP_HEIGHT: &str = "--popup-height";
const POSITIONER_WIDTH: &str = "--positioner-width";
const POSITIONER_HEIGHT: &str = "--positioner-height";
const AUTO: &str = "auto";
const GET_ANIMATIONS: &str = "getAnimations";
const FINISHED: &str = "finished";
const EFFECT: &str = "effect";
const GET_TIMING: &str = "getTiming";
const DURATION: &str = "duration";
const ITERATIONS: &str = "iterations";
const INERT_STYLE: &str = " pointer-events: none;";
const NO_TRANSITION_STYLE: &str = " transition: none;";
const TRANSITION_PROPERTY: &str = "transition";
const STARTING_STYLE_ATTRIBUTE: &str = "data-starting-style";
const INACTIVE_CONTENT_STYLE: &str = "position: absolute; top: 0px; left: 0px;";
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;
const RESIZE_INSTANT_MS: u64 = 100;

static NEXT_TRIGGER: AtomicU32 = AtomicU32::new(1);

fn next_trigger_id() -> TriggerId {
    NEXT_TRIGGER.fetch_add(1, Ordering::Relaxed)
}

type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

#[derive(Clone)]
struct TriggerRecord {
    id: TriggerId,
    value: String,
    element: Element,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpenEvent {
    MouseEnter,
    Click,
    KeyDown,
}

#[derive(Clone, Copy)]
struct Guards {
    before_outside: NodeRef<leptos::html::Span>,
    after_outside: NodeRef<leptos::html::Span>,
    before_inside: NodeRef<leptos::html::Span>,
    after_inside: NodeRef<leptos::html::Span>,
}

#[derive(Clone, Copy)]
struct SizeVars {
    width: RwSignal<Option<String>>,
    height: RwSignal<Option<String>>,
}

impl SizeVars {
    fn new() -> Self {
        Self {
            width: RwSignal::new(None),
            height: RwSignal::new(None),
        }
    }

    fn declarations(&self, width_name: &str, height_name: &str) -> String {
        let mut declarations = String::new();
        let width = self.width.get();
        if let Some(width) = width {
            let declaration = format!(" {width_name}: {width};");
            declarations.push_str(&declaration);
        }
        let height = self.height.get();
        if let Some(height) = height {
            let declaration = format!(" {height_name}: {height};");
            declarations.push_str(&declaration);
        }
        declarations
    }
}

#[derive(Clone, Copy)]
struct Sizing {
    popup_vars: SizeVars,
    positioner_vars: SizeVars,
    previous_size: StoredValue<(f64, f64)>,
    size_run: StoredValue<u64>,
    reset_run: StoredValue<u64>,
    pending: StoredValue<Option<(f64, f64)>>,
}

pub type ValueChange = Callback<(Option<String>, OpenChangeReason)>;

pub type ValueCheck = Callback<(Option<String>, OpenChangeReason), bool>;

#[derive(Clone, Copy)]
pub struct NavigationMenuContext {
    value: Signal<Option<String>>,
    internal_value: RwSignal<Option<String>>,
    accepts_change: StoredValue<Option<ValueCheck>>,
    on_value_change: StoredValue<Option<ValueChange>>,
    transition: TransitionPresence,
    root: ElementSignal,
    positioner: ElementSignal,
    popup: ElementSignal,
    viewport: ElementSignal,
    popup_id: StoredValue<String>,
    viewport_id: StoredValue<String>,
    activation_direction: RwSignal<Option<ActivationDirection>>,
    anchor: ElementSignal,
    anchor_id: RwSignal<Option<TriggerId>>,
    previous_trigger: StoredValue<Option<Element>, LocalStorage>,
    close_reason: StoredValue<Option<OpenChangeReason>>,
    triggers: StoredValue<Vec<TriggerRecord>, LocalStorage>,
    hover: StoredValue<Option<Hover>, LocalStorage>,
    opened_with: StoredValue<Option<OpenedWith>>,
    sticks: StoredValue<bool>,
    stick_run: StoredValue<u64>,
    pointer_type: StoredValue<String>,
    sizing: Sizing,
    guards: Guards,
    delay: u32,
    close_delay: u32,
    orientation: Orientation,
}

impl NavigationMenuContext {
    pub fn value(&self) -> Option<String> {
        self.value.get()
    }

    pub fn is_open(&self) -> bool {
        let value = self.value.get();
        value.is_some()
    }

    pub fn set_value(&self, next: Option<String>, reason: OpenChangeReason) {
        let current = self.value.get_untracked();
        let has_changed = next != current;
        let accepts_change = self.accepts_change.get_value();
        if has_changed && let Some(accepts_change) = accepts_change {
            let is_accepted = accepts_change.run((next.clone(), reason));
            if !is_accepted {
                return;
            }
        }
        let is_closing = next.is_none();
        if is_closing {
            self.close_reason.set_value(Some(reason));
        }
        let on_value_change = self.on_value_change.get_value();
        if has_changed && let Some(on_value_change) = on_value_change {
            on_value_change.run((next.clone(), reason));
        }
        if is_closing {
            self.activation_direction.set(None);
            self.opened_with.set_value(None);
            self.pointer_type.set_value(String::new());
        }
        let is_opening = next.is_some();
        self.internal_value.set(next);
        self.tell_hover(is_opening, reason);
    }

    pub fn close(&self) {
        self.set_value(None, OpenChangeReason::ImperativeAction);
    }

    fn tell_hover(&self, is_open: bool, reason: OpenChangeReason) {
        let hover = self.hover.try_get_value().flatten();
        let Some(hover) = hover else {
            return;
        };
        if is_open {
            let with = opened_with_of(reason);
            hover.opened(with);
            return;
        }
        let by_hover = reason == OpenChangeReason::TriggerHover;
        hover.closed(by_hover);
    }

    fn forget_press(&self) {
        let hover = self.hover.try_get_value().flatten();
        if let Some(hover) = hover {
            hover.forget_press();
        }
    }

    fn is_mounted(&self) -> bool {
        self.transition.is_mounted()
    }

    fn is_starting(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Starting)
    }

    fn is_ending(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Ending)
    }

    fn is_active(&self, item: &str) -> bool {
        let value = self.value.get();
        value.as_deref() == Some(item)
    }

    fn interactions_enabled(&self) -> bool {
        let has_positioner = self.positioner.with_untracked(Option::is_some);
        let is_closed = self.value.with_untracked(Option::is_none);
        has_positioner || is_closed
    }

    fn value_of_trigger(&self, id: TriggerId) -> Option<String> {
        self.triggers.with_value(|triggers| {
            let record = triggers.iter().find(|record| record.id == id);
            record.map(|record| record.value.clone())
        })
    }

    fn trigger_of_value(&self, value: &str) -> Option<TriggerRecord> {
        self.triggers.with_value(|triggers| {
            let record = triggers.iter().find(|record| record.value == value);
            record.cloned()
        })
    }

    fn holds_trigger(&self, element: &Element) -> bool {
        let found = element.closest(&trigger_attribute_selector());
        matches!(found, Ok(Some(_)))
    }

    fn start_sticking(&self) {
        self.sticks.set_value(true);
        let number = next_run(self.stick_run);
        let sticks = self.sticks;
        let stick_run = self.stick_run;
        set_timeout(
            move || {
                let is_current = is_run(stick_run, number);
                if is_current {
                    let _ = sticks.try_set_value(false);
                }
            },
            std::time::Duration::from_millis(u64::from(PATIENT_CLICK_THRESHOLD)),
        );
    }

    fn content_shown(&self) {
        let popup = self.popup.get_untracked();
        let positioner = self.positioner.get_untracked();
        let (Some(popup), Some(positioner)) = (popup, positioner) else {
            return;
        };
        let pending = self.sizing.pending.get_value();
        self.sizing.pending.set_value(None);
        let (width, height) = match pending {
            Some(size) => size,
            None => css_dimensions(&popup),
        };
        self.sizing
            .handle_value_change(*self, &popup, &positioner, width, height);
    }

    fn is_still_active(&self, item: &str) -> bool {
        let value = self.value.try_get_untracked().flatten();
        value.as_deref() == Some(item)
    }
}

impl Sizing {
    fn new() -> Self {
        Self {
            popup_vars: SizeVars::new(),
            positioner_vars: SizeVars::new(),
            previous_size: StoredValue::new((0.0, 0.0)),
            size_run: StoredValue::new(0),
            reset_run: StoredValue::new(0),
            pending: StoredValue::new(None),
        }
    }

    fn set_popup(&self, popup: &Element, width: &str, height: &str) {
        set_property(popup, POPUP_WIDTH, width);
        set_property(popup, POPUP_HEIGHT, height);
        self.popup_vars.width.set(Some(width.to_string()));
        self.popup_vars.height.set(Some(height.to_string()));
    }

    fn set_positioner(&self, positioner: &Element, width: &str, height: &str) {
        set_property(positioner, POSITIONER_WIDTH, width);
        set_property(positioner, POSITIONER_HEIGHT, height);
        self.positioner_vars.width.set(Some(width.to_string()));
        self.positioner_vars.height.set(Some(height.to_string()));
    }

    fn set_auto_sizes(&self, popup: &Element) {
        self.set_popup(popup, AUTO, AUTO);
    }

    fn clear_fixed_sizes(&self, popup: &Element, positioner: &Element) {
        remove_property(popup, POPUP_WIDTH);
        remove_property(popup, POPUP_HEIGHT);
        remove_property(positioner, POSITIONER_WIDTH);
        remove_property(positioner, POSITIONER_HEIGHT);
        self.popup_vars.width.set(None);
        self.popup_vars.height.set(None);
        self.positioner_vars.width.set(None);
        self.positioner_vars.height.set(None);
    }

    fn set_shared_fixed_size(
        &self,
        popup: &Element,
        positioner: &Element,
        width: f64,
        height: f64,
    ) {
        let width = pixels(width);
        let height = pixels(height);
        self.set_popup(popup, &width, &height);
        self.set_positioner(positioner, &width, &height);
    }

    fn cancel_auto_size_reset(&self) {
        let _ = next_run(self.reset_run);
    }

    fn schedule_auto_size_reset(&self, popup: Element) {
        let number = next_run(self.reset_run);
        let sizing = *self;
        run_once_animations_finish(popup.clone(), move || {
            let is_current = is_run(sizing.reset_run, number);
            if is_current {
                sizing.set_auto_sizes(&popup);
            }
        });
    }

    fn handle_value_change(
        &self,
        context: NavigationMenuContext,
        popup: &Element,
        positioner: &Element,
        current_width: f64,
        current_height: f64,
    ) {
        self.cancel_auto_size_reset();
        self.clear_fixed_sizes(popup, positioner);
        let (width, height) = css_dimensions(popup);
        let (previous_width, previous_height) = self.previous_size.get_value();
        let measured_width = or_previous(width, previous_width);
        let measured_height = or_previous(height, previous_height);
        let has_no_width = current_width == 0.0;
        let has_no_height = current_height == 0.0;
        let starts_empty = has_no_width || has_no_height;
        let (from_width, from_height) = match starts_empty {
            true => (measured_width, measured_height),
            false => (current_width, current_height),
        };
        let from_width = pixels(from_width);
        let from_height = pixels(from_height);
        self.set_popup(popup, &from_width, &from_height);
        let to_width = pixels(measured_width);
        let to_height = pixels(measured_height);
        self.set_positioner(positioner, &to_width, &to_height);
        let number = next_run(self.size_run);
        let sizing = *self;
        let popup = popup.clone();
        request_animation_frame(move || {
            let is_current = is_run(sizing.size_run, number);
            if !is_current {
                return;
            }
            let is_open = context.value.try_get_untracked().flatten().is_some();
            if !is_open {
                return;
            }
            sizing.set_popup(&popup, &to_width, &to_height);
            sizing.schedule_auto_size_reset(popup);
        });
    }

    fn sync_current_size(&self, popup: &Element, positioner: &Element) {
        let _ = next_run(self.size_run);
        self.cancel_auto_size_reset();
        self.clear_fixed_sizes(popup, positioner);
        let (width, height) = css_dimensions(popup);
        let has_no_width = width == 0.0;
        let has_no_height = height == 0.0;
        let is_empty = has_no_width || has_no_height;
        if is_empty {
            return;
        }
        self.previous_size.set_value((width, height));
        self.set_auto_sizes(popup);
        let width = pixels(width);
        let height = pixels(height);
        self.set_positioner(positioner, &width, &height);
    }

    fn stop(&self) {
        let _ = next_run(self.size_run);
        self.cancel_auto_size_reset();
        self.pending.set_value(None);
    }
}

#[derive(Clone)]
struct ItemContext {
    value: String,
    element: ElementSignal,
}

#[derive(Clone, Copy)]
struct MenuComposite(Composite);

fn use_navigation_menu() -> NavigationMenuContext {
    let context = use_context::<NavigationMenuContext>();
    context.expect("a navigation menu part is drawn inside NavigationMenuRoot")
}

fn use_item() -> ItemContext {
    let context = use_context::<ItemContext>();
    context.expect("a navigation menu trigger or content is drawn inside NavigationMenuItem")
}

#[component]
pub fn NavigationMenuRoot(
    #[prop(optional, into)] value: Option<Signal<Option<String>>>,
    #[prop(optional, into)] default_value: Option<String>,
    #[prop(optional, into)] accepts_change: Option<ValueCheck>,
    #[prop(optional, into)] on_value_change: Option<ValueChange>,
    #[prop(default = DEFAULT_DELAY)] delay: u32,
    #[prop(default = DEFAULT_CLOSE_DELAY)] close_delay: u32,
    #[prop(optional)] orientation: Orientation,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let internal_value = RwSignal::new(default_value);
    let value = Signal::derive(move || {
        let Some(controlled) = value else {
            return internal_value.get();
        };
        controlled.get()
    });
    let is_open = Signal::derive(move || value.with(Option::is_some));
    let transition = use_transition_status_with(is_open, TransitionOptions::default());
    let context = NavigationMenuContext {
        value,
        internal_value,
        accepts_change: StoredValue::new(accepts_change),
        on_value_change: StoredValue::new(on_value_change),
        transition,
        root: RwSignal::new_local(None),
        positioner: RwSignal::new_local(None),
        popup: RwSignal::new_local(None),
        viewport: RwSignal::new_local(None),
        popup_id: StoredValue::new(use_id()),
        viewport_id: StoredValue::new(use_id()),
        activation_direction: RwSignal::new(None),
        anchor: RwSignal::new_local(None),
        anchor_id: RwSignal::new(None),
        previous_trigger: StoredValue::new_local(None),
        close_reason: StoredValue::new(None),
        triggers: StoredValue::new_local(Vec::new()),
        hover: StoredValue::new_local(None),
        opened_with: StoredValue::new(None),
        sticks: StoredValue::new(true),
        stick_run: StoredValue::new(0),
        pointer_type: StoredValue::new(String::new()),
        sizing: Sizing::new(),
        guards: Guards {
            before_outside: NodeRef::new(),
            after_outside: NodeRef::new(),
            before_inside: NodeRef::new(),
            after_inside: NodeRef::new(),
        },
        delay,
        close_delay,
        orientation,
    };
    follow_menu(context);
    let open = move || context.is_open().then_some(PRESENT);
    let root_node = context.root;
    view! {
        <nav node_ref=ElementNode(root_node) class=move || class.get() data-open=open>
            <Provider value=context>{children()}</Provider>
        </nav>
    }
}

fn follow_menu(context: NavigationMenuContext) {
    let is_open = Signal::derive(move || context.is_open());
    let closing = Signal::derive(move || context.is_ending());
    let positioner: Signal<Option<Element>, LocalStorage> = context.positioner.into();
    let anchor_id: Signal<Option<TriggerId>> = context.anchor_id.into();
    let enabled = Signal::derive(move || {
        let has_positioner = context.positioner.with(Option::is_some);
        let is_closed = context.value.with(Option::is_none);
        has_positioner || is_closed
    });
    let settings = Signal::derive(move || {
        let is_mounted = context.is_mounted();
        let has_positioner = context.positioner.with(Option::is_some);
        let is_placed = is_mounted && has_positioner;
        let rest_ms = match is_placed {
            true => 0,
            false => context.delay,
        };
        HoverSettings {
            close_delay: context.close_delay,
            rest_ms,
            safe_polygon: true,
            block_pointer_events: true,
            popup_close_delay: context.close_delay,
            ..HoverSettings::default()
        }
    });
    let hover_open = Callback::new(move |trigger: TriggerId| {
        let is_touch = context.pointer_type.get_value() == TOUCH;
        if is_touch {
            return;
        }
        let enabled = context.interactions_enabled();
        if !enabled {
            return;
        }
        let Some(item) = context.value_of_trigger(trigger) else {
            return;
        };
        let is_open = context.value.with_untracked(Option::is_some);
        if is_open {
            context.set_value(Some(item), OpenChangeReason::TriggerHover);
            return;
        }
        context.start_sticking();
        context.opened_with.set_value(Some(OpenedWith::Hover));
        context.set_value(Some(item), OpenChangeReason::TriggerHover);
    });
    let hover_close = Callback::new(move |()| {
        let is_touch = context.pointer_type.get_value() == TOUCH;
        if is_touch {
            return;
        }
        let enabled = context.interactions_enabled();
        if !enabled {
            return;
        }
        context.set_value(None, OpenChangeReason::TriggerHover);
    });
    let scope = Callback::new(move |()| {
        let anchor = context.anchor.get_untracked()?;
        anchor.closest(LIST_SELECTOR).ok().flatten()
    });
    let hover = use_hover_intent(HoverOptions {
        enabled,
        settings,
        open: is_open,
        trigger: anchor_id,
        closing,
        popup: positioner,
        scope: Some(scope),
        ..HoverOptions::new(hover_open, hover_close)
    });
    context.hover.set_value(Some(hover));
    let is_trigger = Callback::new(move |element: Element| context.holds_trigger(&element));
    let on_dismiss = Callback::new(move |(reason, _event): (OpenChangeReason, Event)| {
        context.set_value(None, reason);
    });
    let events = OutsidePressEvents {
        mouse: PressMode::Intentional,
        touch: PressMode::Intentional,
    };
    let dismiss_open = Signal::derive(move || {
        let is_open = context.is_open();
        let has_positioner = context.positioner.with(Option::is_some);
        is_open && has_positioner
    });
    use_dismiss(DismissOptions {
        open: dismiss_open,
        popup: positioner,
        outside_press_events: Signal::stored(events),
        is_trigger: Some(is_trigger),
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    let is_closed = Signal::derive(move || !context.is_open());
    use_open_change_complete(context.transition, is_open, is_closed, move || {
        let is_open = context.value.try_get_untracked().flatten().is_some();
        if is_open {
            return;
        }
        unmount_menu(context);
    });
    Effect::new(move |_| {
        let value = context.value.get();
        let Some(value) = value else {
            return;
        };
        let record = context.trigger_of_value(&value);
        let Some(record) = record else {
            return;
        };
        context
            .previous_trigger
            .set_value(Some(record.element.clone()));
        context.anchor.set(Some(record.element));
        context.anchor_id.set(Some(record.id));
    });
    Effect::new(move |_| {
        let is_open = context.is_open();
        if is_open {
            return;
        }
        context.sticks.set_value(true);
        let _ = next_run(context.stick_run);
        context.sizing.stop();
        context.pointer_type.set_value(String::new());
    });
    Effect::new(move |_| {
        let is_mounted = context.is_mounted();
        if is_mounted {
            return;
        }
        context.sizing.previous_size.set_value((0.0, 0.0));
    });
    let resize_listener: StoredValue<Option<Listener>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let is_open = context.is_open();
        let popup = context.popup.get();
        let positioner = context.positioner.get();
        resize_listener.set_value(None);
        let (Some(popup), Some(positioner)) = (popup, positioner) else {
            return;
        };
        if !is_open {
            return;
        }
        let sizing = context.sizing;
        let listener = Listener::new(window().as_ref(), "resize", BUBBLE, move |_| {
            let popup = popup.clone();
            let positioner = positioner.clone();
            request_animation_frame(move || sizing.sync_current_size(&popup, &positioner));
        });
        resize_listener.set_value(Some(listener));
    });
    Effect::new(move |_| {
        let is_open = context.is_open();
        if is_open {
            return;
        }
        let popup = context.popup.get_untracked();
        let positioner = context.positioner.get_untracked();
        let (Some(popup), Some(positioner)) = (popup, positioner) else {
            return;
        };
        let size = fixed_positioner_size(context.sizing);
        let Some((width, height)) = size else {
            return;
        };
        context
            .sizing
            .set_shared_fixed_size(&popup, &positioner, width, height);
    });
    Effect::new(move |_| {
        let status = context.transition.status();
        let is_open = context.is_open();
        let popup = context.popup.get();
        let positioner = context.positioner.get();
        let (Some(popup), Some(positioner)) = (popup, positioner) else {
            return;
        };
        let has_status = status.is_some();
        if !is_open || !has_status {
            return;
        }
        let is_pending = context.sizing.pending.with_value(Option::is_some);
        if is_pending {
            return;
        }
        let (width, height) = css_dimensions(&popup);
        context
            .sizing
            .handle_value_change(context, &popup, &positioner, width, height);
    });
    let observer: StoredValue<Option<SizeObserver>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let popup = context.popup.get();
        observer.set_value(None);
        let Some(popup) = popup else {
            return;
        };
        let watched = SizeObserver::new(&popup, context.sizing.previous_size);
        observer.set_value(watched);
    });
}

fn unmount_menu(context: NavigationMenuContext) {
    let reason = context.close_reason.get_value();
    let allows_return = returns_focus(reason);
    let popup = context.popup.get_untracked();
    let previous = context.previous_trigger.get_value();
    let focus_is_inside = popup.as_ref().is_some_and(focus_is_in_or_lost);
    let returns = allows_return && focus_is_inside;
    if returns && let Some(previous) = previous {
        let element = previous.dyn_ref::<HtmlElement>();
        if let Some(element) = element {
            let _ = element.focus();
        }
        context.previous_trigger.set_value(None);
    }
    context.activation_direction.set(None);
    context.close_reason.set_value(None);
    context.transition.set_mounted(false);
    context.popup.set(None);
    context.positioner.set(None);
    context.viewport.set(None);
    context.anchor.set(None);
    context.anchor_id.set(None);
}

fn focus_is_in_or_lost(popup: &Element) -> bool {
    let active = document().active_element();
    let Some(active) = active else {
        return true;
    };
    let body = document().body();
    let is_body = body.is_some_and(|body| {
        let body: &Node = body.as_ref();
        body.is_same_node(Some(active.as_ref()))
    });
    let node: &Node = active.as_ref();
    let is_inside = popup.contains(Some(node));
    is_body || is_inside
}

fn fixed_positioner_size(sizing: Sizing) -> Option<(f64, f64)> {
    let width = sizing.positioner_vars.width.get_untracked();
    let height = sizing.positioner_vars.height.get_untracked();
    let width = parse_pixels(width.as_deref());
    let height = parse_pixels(height.as_deref());
    let has_width = width > 0.0;
    let has_height = height > 0.0;
    let is_fixed = has_width && has_height;
    is_fixed.then_some((width, height))
}

#[component]
pub fn NavigationMenuList(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_navigation_menu();
    let composite_orientation = composite_orientation_of(context.orientation);
    let composite = use_composite(CompositeOptions {
        orientation: composite_orientation,
        loops: false,
        ..CompositeOptions::default()
    });
    let open = move || context.is_open().then_some(PRESENT);
    let on_key_down = move |event: ev::KeyboardEvent| {
        composite.key_down(&event);
        let key = event.key();
        let stops = list_stops_key(context.orientation, &key);
        if stops {
            event.stop_propagation();
        }
    };
    view! {
        <ul class=move || class.get() data-open=open on:keydown=on_key_down>
            <Provider value=MenuComposite(composite)>{children()}</Provider>
        </ul>
    }
}

#[component]
pub fn NavigationMenuItem(
    #[prop(into, optional)] value: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let value = value.unwrap_or_else(use_id);
    let element = RwSignal::new_local(None);
    let item = ItemContext { value, element };
    view! {
        <li node_ref=ElementNode(element) class=move || class.get()>
            <Provider value=item>{children()}</Provider>
        </li>
    }
}

#[component]
pub fn NavigationMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_navigation_menu();
    let item = use_item();
    let item_value = StoredValue::new(item.value.clone());
    let item_element = item.element;
    let id = next_trigger_id();
    let element: ElementSignal = RwSignal::new_local(None);
    let composite = use_context::<MenuComposite>();
    let composite_node = NodeRef::<leptos::html::Button>::new();
    if let Some(MenuComposite(composite)) = composite {
        let _ = use_composite_item(composite, composite_node, disabled, Signal::stored(false));
    }
    Effect::new(move |_| {
        let li = item_element.get();
        let Some(li) = li else {
            return;
        };
        let found = li.query_selector(TRIGGER_SELECTOR).ok().flatten();
        let Some(found) = found else {
            return;
        };
        NodeRefContainer::<leptos::html::Button>::load(composite_node, &found);
        let value = item_value.get_value();
        context.triggers.update_value(|triggers| {
            triggers.retain(|record| record.id != id);
            triggers.push(TriggerRecord {
                id,
                value,
                element: found.clone(),
            });
        });
        let hover = context.hover.get_value();
        if let Some(hover) = hover {
            hover.add_trigger(id, found.clone());
        }
        element.set(Some(found));
    });
    on_cleanup(move || {
        let _ = context.triggers.try_update_value(|triggers| {
            triggers.retain(|record| record.id != id);
        });
        let hover = context.hover.try_get_value().flatten();
        if let Some(hover) = hover {
            hover.remove_trigger(id);
        }
    });
    let is_active = Memo::new(move |_| item_value.with_value(|value| context.is_active(value)));
    let expanded = move || bool_text(is_active.get());
    let controls = move || {
        let is_active = is_active.get();
        let has_popup = context.popup.with(Option::is_some);
        let shows = is_active && has_popup;
        shows.then(|| context.popup_id.get_value())
    };
    let popup_open = move || is_active.get().then_some(PRESENT);
    let disabled_attribute = move || disabled.get().then_some(PRESENT);
    let trigger = TriggerActions {
        context,
        item_value,
        element,
        disabled,
    };
    let on_click = Callback::new(move |event: ev::MouseEvent| trigger.click(&event));
    let on_key_down = Callback::new(move |event: ev::KeyboardEvent| trigger.key_down(&event));
    let on_pointer_down = Callback::new(move |event: ev::PointerEvent| {
        let pointer_type = event.pointer_type();
        context.pointer_type.set_value(pointer_type);
    });
    let on_mouse_enter = move |_event: ev::MouseEvent| trigger.open_event(OpenEvent::MouseEnter);
    let on_pointer_enter = move |event: ev::PointerEvent| {
        let pointer_type = event.pointer_type();
        context.pointer_type.set_value(pointer_type);
    };
    let on_blur = move |event: ev::FocusEvent| trigger.blur(&event);
    let guards = context.guards;
    let before_outside = Callback::new(move |event: FocusEvent| trigger.before_outside(&event));
    let after_outside = Callback::new(move |event: FocusEvent| trigger.after_outside(&event));
    let owns = move || context.viewport_id.get_value();
    let children = StoredValue::new(children);
    view! {
        <AttributeInterceptor let:attrs>
            <Button
                {..attrs}
                class=class
                disabled=disabled
                focusable_when_disabled=Signal::stored(true)
                tabindex=0
                on_click=on_click
                on_key_down=on_key_down
                on_pointer_down=on_pointer_down
                on:mouseenter=on_mouse_enter
                on:pointerenter=on_pointer_enter
                on:blur=on_blur
                attr:aria-expanded=expanded
                attr:aria-controls=controls
                attr:data-base-ui-navigation-menu-trigger=PRESENT
                attr:data-popup-open=popup_open
                attr:data-pressed=popup_open
                attr:data-disabled=disabled_attribute
            >
                {children.with_value(|children| children())}
            </Button>
            <Show when=move || is_active.get()>
                <FocusGuard node_ref=guards.before_outside on_focus=before_outside/>
                <span aria-owns=owns style=OWNER_VISUALLY_HIDDEN_STYLE></span>
                <FocusGuard node_ref=guards.after_outside on_focus=after_outside/>
            </Show>
        </AttributeInterceptor>
    }
}

#[derive(Clone, Copy)]
struct TriggerActions {
    context: NavigationMenuContext,
    item_value: StoredValue<String>,
    element: ElementSignal,
    disabled: Signal<bool>,
}

impl TriggerActions {
    fn item(&self) -> String {
        self.item_value.get_value()
    }

    fn is_active(&self) -> bool {
        let item = self.item();
        self.context.is_still_active(&item)
    }

    fn click(&self, _event: &ev::MouseEvent) {
        let context = self.context;
        let is_open = context.value.with_untracked(Option::is_some);
        let is_active = self.is_active();
        let opened_with = context.opened_with.get_value();
        let sticks = context.sticks.get_value();
        let is_disabled = self.disabled.get_untracked();
        let enabled = context.interactions_enabled();
        self.open_event(OpenEvent::Click);
        if is_disabled || !enabled {
            return;
        }
        let state = PressState {
            is_open,
            is_active,
            opened_with,
            sticks,
        };
        let opens = press_opens(state);
        if !opens {
            context.set_value(None, OpenChangeReason::TriggerPress);
            return;
        }
        context.opened_with.set_value(Some(OpenedWith::Press));
        let item = self.item();
        context.set_value(Some(item), OpenChangeReason::TriggerPress);
    }

    fn key_down(&self, event: &ev::KeyboardEvent) {
        let key = event.key();
        let is_rtl = is_rtl(self.element.get_untracked().as_ref());
        let opens = opens_on_key(self.context.orientation, &key, is_rtl);
        if !opens {
            return;
        }
        let item = self.item();
        self.context
            .set_value(Some(item), OpenChangeReason::ListNavigation);
        self.open_event(OpenEvent::KeyDown);
        event.prevent_default();
        event.stop_propagation();
    }

    fn open_event(&self, kind: OpenEvent) {
        let is_disabled = self.disabled.get_untracked();
        if is_disabled {
            return;
        }
        let context = self.context;
        let popup = context.popup.get_untracked();
        let positioner = context.positioner.get_untracked();
        let (Some(popup), Some(positioner)) = (popup, positioner) else {
            self.activate(kind);
            return;
        };
        let (width, height) = css_dimensions(&popup);
        self.activate(kind);
        let width_text = pixels(width);
        let height_text = pixels(height);
        context.sizing.set_popup(&popup, &width_text, &height_text);
        let _ = positioner;
        context.sizing.pending.set_value(Some((width, height)));
    }

    fn activate(&self, kind: OpenEvent) {
        let context = self.context;
        let previous = context.previous_trigger.get_value();
        let element = self.element.get_untracked();
        let is_mounted = context.transition.is_mounted();
        if is_mounted && let (Some(previous), Some(element)) = (previous, element.as_ref()) {
            let previous_corner = corner_of(&previous);
            let next_corner = corner_of(element);
            let direction = activation_direction(context.orientation, previous_corner, next_corner);
            if let Some(direction) = direction {
                context.activation_direction.set(Some(direction));
            }
        }
        let is_open = context.value.with_untracked(Option::is_some);
        let is_click = kind == OpenEvent::Click;
        if !is_click && is_open {
            context.opened_with.set_value(None);
        }
        let is_mouse = kind == OpenEvent::MouseEnter;
        if is_mouse && is_open {
            context.forget_press();
        }
        let is_touch = context.pointer_type.get_value() == TOUCH;
        if is_touch && !is_click {
            return;
        }
        let is_key = kind == OpenEvent::KeyDown;
        if !is_open || is_key {
            return;
        }
        let reason = match kind {
            OpenEvent::MouseEnter => OpenChangeReason::TriggerHover,
            _ => OpenChangeReason::TriggerPress,
        };
        let item = self.item();
        let is_active = self.is_active();
        if is_click && is_active {
            return;
        }
        context.set_value(Some(item), reason);
    }

    fn blur(&self, event: &ev::FocusEvent) {
        let context = self.context;
        let popup = context.popup.get_untracked();
        let has_positioner = context.positioner.with_untracked(Option::is_some);
        let Some(popup) = popup else {
            return;
        };
        if !has_positioner {
            return;
        }
        let element = self.element.get_untracked();
        let root = context.root.get_untracked();
        let is_outside = is_outside_menu_event(element.as_ref(), event, &popup, root.as_ref());
        if is_outside {
            context.set_value(None, OpenChangeReason::FocusOut);
        }
    }

    fn before_outside(&self, event: &FocusEvent) {
        let context = self.context;
        let positioner = context.positioner.get_untracked();
        let comes_from_outside = positioner
            .as_ref()
            .is_some_and(|positioner| is_outside_event(event, positioner));
        if comes_from_outside {
            focus_node(context.guards.before_inside);
            return;
        }
        let element = self.element.get_untracked();
        let previous = tabbable_beside_focus(TabDirection::Backward, element.as_ref());
        focus_element(previous);
    }

    fn after_outside(&self, event: &FocusEvent) {
        let context = self.context;
        let positioner = context.positioner.get_untracked();
        let comes_from_outside = positioner
            .as_ref()
            .is_some_and(|positioner| is_outside_event(event, positioner));
        let element = self.element.get_untracked();
        if comes_from_outside {
            let inside = context.guards.after_inside.get_untracked();
            let target: Option<HtmlElement> = match inside {
                Some(inside) => Some(inside.into()),
                None => element.and_then(|element| element.dyn_into::<HtmlElement>().ok()),
            };
            focus_element(target);
            return;
        }
        let next = tabbable_beside_focus(TabDirection::Forward, element.as_ref());
        let root = context.root.get_untracked();
        let stays_in_menu = is_inside(root.as_ref(), next.as_ref());
        focus_element(next);
        if !stays_in_menu {
            context.set_value(None, OpenChangeReason::FocusOut);
        }
    }
}

fn is_outside_menu_event(
    current: Option<&Element>,
    event: &FocusEvent,
    popup: &Element,
    root: Option<&Element>,
) -> bool {
    let related = event.related_target();
    let related = related.and_then(|target| target.dyn_into::<Element>().ok());
    let current_inside = is_inside(Some(popup), current);
    let related_in_popup = is_inside(Some(popup), related.as_ref());
    let related_in_root = is_inside(root, related.as_ref());
    let stays = current_inside || related_in_popup || related_in_root;
    !stays
}

fn is_inside<T: AsRef<Node>>(container: Option<&Element>, element: Option<&T>) -> bool {
    let (Some(container), Some(element)) = (container, element) else {
        return false;
    };
    container.contains(Some(element.as_ref()))
}

#[component]
pub fn NavigationMenuIcon(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = use_navigation_menu();
    let item = use_item();
    let item_value = StoredValue::new(item.value);
    let popup_open = move || {
        let is_active = item_value.with_value(|value| context.is_active(value));
        is_active.then_some(PRESENT)
    };
    let drawn = match children {
        Some(children) => children().into_any(),
        None => "▼".into_any(),
    };
    view! {
        <span aria-hidden=TRUE class=move || class.get() data-popup-open=popup_open>
            {drawn}
        </span>
    }
}

#[component]
pub fn NavigationMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_navigation_menu();
    let item = use_item();
    let item_value = StoredValue::new(item.value);
    let open = Signal::derive(move || {
        let popup_mounted = context.is_mounted();
        let is_active = item_value.with_value(|value| context.is_active(value));
        popup_mounted && is_active
    });
    let transition = use_transition_status_with(open, TransitionOptions::default());
    let is_closed = Signal::derive(move || !open.get());
    use_open_change_complete(transition, open, is_closed, move || {
        let is_open = open.try_get_untracked().unwrap_or(false);
        if !is_open {
            transition.set_mounted(false);
        }
    });
    Effect::new(move |_| {
        let popup_mounted = context.is_mounted();
        if popup_mounted {
            return;
        }
        transition.set_mounted(false);
    });
    let composite = use_composite(CompositeOptions {
        orientation: CompositeOrientation::Both,
        loops: true,
        ..CompositeOptions::default()
    });
    let element: ElementSignal = RwSignal::new_local(None);
    let focus_inside = RwSignal::new(false);
    Effect::new(move |_| {
        let is_open = open.get();
        let loaded = element.get();
        let is_shown = is_open && loaded.is_some();
        if is_shown {
            context.content_shown();
        }
    });
    let is_mounted = Memo::new(move |_| transition.is_mounted());
    let view_state = ContentView {
        context,
        open,
        transition,
        composite,
        element,
        focus_inside,
        class,
    };
    let children = StoredValue::new(children);
    let attributes: StoredValue<Option<AnyAttribute>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let should_mount = is_mounted.get();
        let viewport = context.viewport.get();
        if !should_mount {
            return;
        }
        let Some(viewport) = viewport else {
            return;
        };
        let Ok(viewport) = viewport.dyn_into::<HtmlElement>() else {
            return;
        };
        let children = children.get_value();
        let attributes = attributes.get_value();
        let attributes = attributes.unwrap_or_else(|| ().into_any_attr());
        let mounted = mount_to(viewport, move || {
            provide_context(MenuComposite(composite));
            untrack(|| view_state.draw(children.clone(), attributes.clone()))
        });
        let mounted = StoredValue::new_local(Some(mounted));
        Owner::on_cleanup(move || {
            let _ = mounted.try_update_value(|mounted| {
                mounted.take();
            });
            let _ = element.try_set(None);
        });
    });
    view! {
        <AttributeInterceptor let:attrs>
            {
                attributes.set_value(Some(attrs));
            }
        </AttributeInterceptor>
    }
}

#[derive(Clone, Copy)]
struct ContentView {
    context: NavigationMenuContext,
    open: Signal<bool>,
    transition: TransitionPresence,
    composite: Composite,
    element: ElementSignal,
    focus_inside: RwSignal<bool>,
    class: MaybeProp<String>,
}

impl ContentView {
    fn draw(self, children: ChildrenFn, attributes: AnyAttribute) -> impl IntoView {
        let context = self.context;
        let open = self.open;
        let transition = self.transition;
        let focus_inside = self.focus_inside;
        let composite = self.composite;
        let class = self.class;
        let is_inactive = move || {
            let is_open = open.get();
            let is_mounted = transition.is_mounted();
            !is_open && is_mounted
        };
        let style = move || is_inactive().then_some(INACTIVE_CONTENT_STYLE);
        let inert = move || {
            let inactive = is_inactive();
            let has_focus = focus_inside.get();
            let blocks = inactive && !has_focus;
            blocks.then_some(PRESENT)
        };
        let open_attribute_value = move || open_attribute(open.get());
        let closed = move || closed_attribute(open.get());
        let starting = move || transition.starting_style();
        let ending = move || transition.ending_style();
        let direction = move || {
            let is_open = context.is_open();
            let direction = context.activation_direction.get();
            let shown = direction.filter(|_| is_open);
            shown.map(ActivationDirection::as_str)
        };
        let content_node = ContentNode {
            element: self.element,
            transition,
        };
        let on_focus_in = move |event: ev::FocusEvent| {
            let target = event.target();
            let target = target.and_then(|target| target.dyn_into::<Element>().ok());
            let is_guard =
                target.is_some_and(|target| target.has_attribute("data-base-ui-focus-guard"));
            if is_guard {
                return;
            }
            focus_inside.set(true);
        };
        let on_focus_out = move |event: ev::FocusEvent| {
            let current = event.current_target();
            let current = current.and_then(|current| current.dyn_into::<Element>().ok());
            let related = event.related_target();
            let related = related.and_then(|related| related.dyn_into::<Element>().ok());
            let stays = is_inside(current.as_ref(), related.as_ref());
            if !stays {
                focus_inside.set(false);
            }
        };
        let on_key_down = move |event: ev::KeyboardEvent| composite.key_down(&event);
        view! {
            <div
                {..attributes}
                node_ref=content_node
                class=move || class.get()
                style=style
                inert=inert
                data-open=open_attribute_value
                data-closed=closed
                data-starting-style=starting
                data-ending-style=ending
                data-activation-direction=direction
                on:focusin=on_focus_in
                on:focusout=on_focus_out
                on:keydown=on_key_down
            >
                {children()}
            </div>
        }
    }
}

#[derive(Clone, Copy)]
struct ContentNode {
    element: ElementSignal,
    transition: TransitionPresence,
}

impl<E: ElementType> NodeRefContainer<E> for ContentNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
        let node = self.transition.node();
        NodeRefContainer::<E>::load(node, element);
    }
}

#[component]
pub fn NavigationMenuLink(
    #[prop(into, optional)] active: Signal<bool>,
    #[prop(optional)] close_on_click: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_navigation_menu();
    let node = NodeRef::<leptos::html::A>::new();
    let composite = use_context::<MenuComposite>();
    let item = composite.map(|MenuComposite(composite)| {
        use_composite_item(
            composite,
            node,
            Signal::stored(false),
            Signal::stored(false),
        )
    });
    let current = move || active.get().then_some(PAGE);
    let active_attribute = move || active.get().then_some(PRESENT);
    let on_click = move |_event: ev::MouseEvent| {
        if close_on_click {
            context.set_value(None, OpenChangeReason::LinkPress);
        }
    };
    let on_focus = move |_event: ev::FocusEvent| {
        if let Some(item) = item {
            item.take_tab_stop();
        }
    };
    let on_blur = move |event: ev::FocusEvent| {
        let popup = context.popup.get_untracked();
        let has_positioner = context.positioner.with_untracked(Option::is_some);
        let Some(popup) = popup else {
            return;
        };
        if !has_positioner {
            return;
        }
        let current = event.current_target();
        let current = current.and_then(|current| current.dyn_into::<Element>().ok());
        let root = context.root.get_untracked();
        let is_outside = is_outside_menu_event(current.as_ref(), &event, &popup, root.as_ref());
        if is_outside {
            context.set_value(None, OpenChangeReason::FocusOut);
        }
    };
    view! {
        <a
            node_ref=node
            class=move || class.get()
            aria-current=current
            data-active=active_attribute
            on:click=on_click
            on:focus=on_focus
            on:blur=on_blur
        >
            {children()}
        </a>
    }
}

#[component]
pub fn NavigationMenuPortal(children: ChildrenFn) -> impl IntoView {
    let context = use_navigation_menu();
    let is_mounted = move || context.is_mounted();
    view! {
        <Show when=is_mounted>
            {
                let children = children.clone();
                view! { <Portal>{children()}</Portal> }
            }
        </Show>
    }
}

#[derive(Clone, Copy)]
struct PositionerContext {
    anchored: AnchorPosition,
}

fn use_positioner() -> PositionerContext {
    let context = use_context::<PositionerContext>();
    context.expect("a navigation menu popup is drawn inside NavigationMenuPositioner")
}

#[component]
pub fn NavigationMenuPositioner(
    #[prop(into, default = Signal::stored(Side::Bottom))] side: Signal<Side>,
    #[prop(into, optional)] side_offset: Signal<f64>,
    #[prop(into, default = Signal::stored(Align::Center))] align: Signal<Align>,
    #[prop(into, optional)] align_offset: Signal<f64>,
    #[prop(default = Sides::all(DEFAULT_COLLISION_PADDING))] collision_padding: Sides,
    #[prop(optional)] collision_avoidance: Option<CollisionAvoidance>,
    #[prop(optional)] anchor: Option<Signal<Option<Element>, LocalStorage>>,
    #[prop(into, optional)] style: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_navigation_menu();
    let avoidance = collision_avoidance.unwrap_or(DROPDOWN_COLLISION_AVOIDANCE);
    let options = Signal::derive(move || PositionerOptions {
        side: side.get(),
        side_offset: side_offset.get(),
        align: align.get(),
        align_offset: align_offset.get(),
        collision_padding,
        collision_avoidance: avoidance,
        arrow_padding: DEFAULT_ARROW_PADDING,
        adaptive_origin: true,
        ..PositionerOptions::default()
    });
    let anchored = use_anchor_position(options);
    let instant = RwSignal::new(context.is_open());
    let is_resizing = StoredValue::new(false);
    let resize_run = StoredValue::new(0_u64);
    Effect::new(move |_| {
        let chosen = anchor.and_then(|anchor| anchor.get());
        let trigger = context.anchor.get();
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
    let focus_listeners: StoredValue<Vec<Listener>, LocalStorage> =
        StoredValue::new_local(Vec::new());
    Effect::new(move |_| {
        let element = anchored.positioner();
        focus_listeners.set_value(Vec::new());
        let Some(element) = element else {
            return;
        };
        let listeners = tabbable_portal_listeners(&element);
        focus_listeners.set_value(listeners);
    });
    let starts_instant = instant.get_untracked();
    if starts_instant {
        set_timeout(
            move || {
                let resizing = is_resizing.try_get_value().unwrap_or(false);
                if !resizing {
                    let _ = instant.try_set(false);
                }
            },
            std::time::Duration::ZERO,
        );
    }
    let resize_listener: StoredValue<Option<Listener>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let is_open = context.is_open();
        resize_listener.set_value(None);
        if !is_open {
            return;
        }
        let listener = Listener::new(window().as_ref(), "resize", BUBBLE, move |_| {
            instant.set(true);
            is_resizing.set_value(true);
            let number = next_run(resize_run);
            set_timeout(
                move || {
                    let is_current = is_run(resize_run, number);
                    if !is_current {
                        return;
                    }
                    let _ = is_resizing.try_set_value(false);
                    let _ = instant.try_set(false);
                },
                std::time::Duration::from_millis(RESIZE_INSTANT_MS),
            );
        });
        resize_listener.set_value(Some(listener));
    });
    provide_context(PositionerContext { anchored });
    let vars = context.sizing.positioner_vars;
    let style = move || {
        let mut text = anchored.positioner_style();
        let sizes = vars.declarations(POSITIONER_WIDTH, POSITIONER_HEIGHT);
        text.push_str(&sizes);
        let extra = style.get();
        if let Some(extra) = extra {
            text.push(' ');
            text.push_str(&extra);
        }
        let is_open = context.is_open();
        if !is_open {
            text.push_str(INERT_STYLE);
        }
        let is_starting = context.is_starting();
        if is_starting {
            text.push_str(NO_TRANSITION_STYLE);
        }
        text
    };
    let open = move || open_attribute(context.is_open());
    let closed = move || closed_attribute(context.is_open());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || anchored.anchor_hidden().then_some(PRESENT);
    let instant_attribute = move || instant.get().then_some(PRESENT);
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
            data-instant=instant_attribute
        >
            {children()}
        </div>
    }
}

fn tabbable_portal_listeners(positioner: &Element) -> Vec<Listener> {
    let target: &web_sys::EventTarget = positioner.as_ref();
    let focusing = positioner.clone();
    let on_focus_in = Listener::new(target, "focusin", CAPTURE, move |event| {
        let Ok(event) = event.dyn_into::<FocusEvent>() else {
            return;
        };
        let comes_from_outside = is_outside_event(&event, &focusing);
        if comes_from_outside {
            enable_focus_inside(&focusing);
        }
    });
    let leaving = positioner.clone();
    let on_focus_out = Listener::new(target, "focusout", CAPTURE, move |event| {
        let Ok(event) = event.dyn_into::<FocusEvent>() else {
            return;
        };
        let goes_outside = is_outside_event(&event, &leaving);
        if goes_outside {
            disable_focus_inside(&leaving);
        }
    });
    vec![on_focus_in, on_focus_out]
}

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

#[component]
pub fn NavigationMenuPopup(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_navigation_menu();
    let anchored = use_positioner().anchored;
    let id = context.popup_id.get_value();
    let vars = context.sizing.popup_vars;
    let style = move || {
        let mut text = origin_side_style(anchored.side());
        let sizes = vars.declarations(POPUP_WIDTH, POPUP_HEIGHT);
        text.push_str(&sizes);
        let is_starting = context.is_starting();
        if is_starting {
            text.push_str(NO_TRANSITION_STYLE);
        }
        text
    };
    let open = move || open_attribute(context.is_open());
    let closed = move || closed_attribute(context.is_open());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || anchored.anchor_hidden().then_some(PRESENT);
    let starting = context.transition.starting_style();
    let ending = move || context.transition.ending_style();
    let popup_node = PopupNode {
        element: context.popup,
        transition: context.transition,
    };
    Effect::new(move |_| {
        let status = context.transition.status();
        let popup = context.popup.get();
        let Some(popup) = popup else {
            return;
        };
        let is_starting = status == Some(TransitionStatus::Starting);
        if is_starting {
            let _ = popup.set_attribute(STARTING_STYLE_ATTRIBUTE, PRESENT);
            return;
        }
        let html_popup = popup.dyn_ref::<HtmlElement>();
        if let Some(html_popup) = html_popup {
            let _ = html_popup.style().remove_property(TRANSITION_PROPERTY);
        }
        let _ = popup.remove_attribute(STARTING_STYLE_ATTRIBUTE);
    });
    view! {
        <nav
            node_ref=popup_node
            id=id
            tabindex=-1
            class=move || class.get()
            style=style
            data-open=open
            data-closed=closed
            data-side=side_name
            data-align=align_name
            data-anchor-hidden=anchor_hidden
            data-starting-style=starting
            data-ending-style=ending
        >
            {children()}
        </nav>
    }
}

fn origin_side_style(side: Side) -> String {
    let is_top = side == Side::Top;
    let is_left = side == Side::Left;
    let is_inline_start = side == Side::InlineStart;
    let is_physical_left = is_left || is_inline_start;
    let is_origin_side = is_top || is_physical_left;
    if !is_origin_side {
        return String::new();
    }
    let vertical = match is_top {
        true => "bottom",
        false => "top",
    };
    let horizontal = match is_physical_left {
        true => "right",
        false => "left",
    };
    format!("position: absolute; {vertical}: 0; {horizontal}: 0;")
}

#[component]
pub fn NavigationMenuViewport(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = use_navigation_menu();
    let id = context.viewport_id.get_value();
    let guards = context.guards;
    let before_inside = Callback::new(move |event: FocusEvent| {
        let positioner = context.positioner.get_untracked();
        let Some(positioner) = positioner else {
            return;
        };
        let comes_from_outside = is_outside_event(&event, &positioner);
        if comes_from_outside {
            let next = tabbable_beside_focus(TabDirection::Forward, Some(&positioner));
            focus_element(next);
            return;
        }
        focus_node(guards.before_outside);
    });
    let after_inside = Callback::new(move |event: FocusEvent| {
        let positioner = context.positioner.get_untracked();
        let Some(positioner) = positioner else {
            return;
        };
        let comes_from_outside = is_outside_event(&event, &positioner);
        if comes_from_outside {
            let previous = tabbable_beside_focus(TabDirection::Backward, Some(&positioner));
            focus_element(previous);
            return;
        }
        focus_node(guards.after_outside);
    });
    let viewport_node = ElementNode(context.viewport);
    view! {
        <FocusGuard node_ref=guards.before_inside on_focus=before_inside/>
        <div node_ref=viewport_node id=id class=move || class.get()></div>
        <FocusGuard node_ref=guards.after_inside on_focus=after_inside/>
    }
}

#[derive(Clone, Copy)]
struct ElementNode(ElementSignal);

impl<E: ElementType> NodeRefContainer<E> for ElementNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.0.set(Some(loaded));
    }
}

struct SizeObserver {
    observer: ResizeObserver,
    _callback: Closure<dyn FnMut(JsValue, ResizeObserver)>,
}

impl SizeObserver {
    fn new(popup: &Element, previous_size: StoredValue<(f64, f64)>) -> Option<Self> {
        let watched = popup.clone();
        let callback = Closure::<dyn FnMut(JsValue, ResizeObserver)>::new(
            move |_entries: JsValue, _observer: ResizeObserver| {
                let Some(element) = watched.dyn_ref::<HtmlElement>() else {
                    return;
                };
                let width = f64::from(element.offset_width());
                let height = f64::from(element.offset_height());
                let _ = previous_size.try_set_value((width, height));
            },
        );
        let observer = ResizeObserver::new(callback.as_ref().unchecked_ref()).ok()?;
        observer.observe(popup);
        Some(Self {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for SizeObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn run_once_animations_finish(element: Element, callback: impl FnOnce() + 'static) {
    request_animation_frame(move || {
        let animations = finite_animations(&element);
        let promises = Array::new();
        for animation in animations {
            let finished = Reflect::get(&animation, &JsValue::from_str(FINISHED));
            let Ok(finished) = finished else {
                continue;
            };
            promises.push(&finished);
        }
        let all = Promise::all_settled(&promises);
        leptos::task::spawn_local(async move {
            let _ = JsFuture::from(all).await;
            callback();
        });
    });
}

fn finite_animations(element: &Element) -> Vec<JsValue> {
    let method = Reflect::get(element, &JsValue::from_str(GET_ANIMATIONS));
    let Ok(method) = method else {
        return Vec::new();
    };
    let Ok(method) = method.dyn_into::<js_sys::Function>() else {
        return Vec::new();
    };
    let Ok(found) = method.call0(element) else {
        return Vec::new();
    };
    let animations = Array::from(&found);
    let mut finite = Vec::new();
    for animation in animations.iter() {
        let ends = animation_ends(&animation);
        if ends {
            finite.push(animation);
        }
    }
    finite
}

fn animation_ends(animation: &JsValue) -> bool {
    let effect = Reflect::get(animation, &JsValue::from_str(EFFECT)).ok();
    let effect = effect.filter(|effect| effect.is_object());
    let Some(effect) = effect else {
        return true;
    };
    let get_timing = Reflect::get(&effect, &JsValue::from_str(GET_TIMING)).ok();
    let get_timing = get_timing.and_then(|method| method.dyn_into::<js_sys::Function>().ok());
    let Some(get_timing) = get_timing else {
        return true;
    };
    let Ok(timing) = get_timing.call0(&effect) else {
        return true;
    };
    let duration = Reflect::get(&timing, &JsValue::from_str(DURATION)).ok();
    let duration = duration.and_then(|value| value.as_f64()).unwrap_or(0.0);
    let iterations = Reflect::get(&timing, &JsValue::from_str(ITERATIONS)).ok();
    let iterations = iterations.and_then(|value| value.as_f64()).unwrap_or(1.0);
    let total = duration * iterations;
    total.is_finite()
}

fn css_dimensions(element: &Element) -> (f64, f64) {
    let Some(element) = element.dyn_ref::<HtmlElement>() else {
        return (0.0, 0.0);
    };
    let style = window().get_computed_style(element).ok().flatten();
    let css_width = style
        .as_ref()
        .and_then(|style| style.get_property_value("width").ok());
    let css_height = style
        .as_ref()
        .and_then(|style| style.get_property_value("height").ok());
    let size = CssSize {
        css_width: css_width.unwrap_or_default(),
        css_height: css_height.unwrap_or_default(),
        offset_width: f64::from(element.offset_width()),
        offset_height: f64::from(element.offset_height()),
    };
    size.dimensions()
}

fn set_property(element: &Element, name: &str, value: &str) {
    let Some(element) = element.dyn_ref::<HtmlElement>() else {
        return;
    };
    let _ = element.style().set_property(name, value);
}

fn remove_property(element: &Element, name: &str) {
    let Some(element) = element.dyn_ref::<HtmlElement>() else {
        return;
    };
    let _ = element.style().remove_property(name);
}

fn pixels(value: f64) -> String {
    format!("{value}px")
}

fn parse_pixels(value: Option<&str>) -> f64 {
    let Some(value) = value else {
        return 0.0;
    };
    let number = value.trim_end_matches("px");
    number.parse().unwrap_or(0.0)
}

fn or_previous(measured: f64, previous: f64) -> f64 {
    let is_empty = measured == 0.0;
    match is_empty {
        true => previous,
        false => measured,
    }
}

fn corner_of(element: &Element) -> TriggerCorner {
    let rect = element.get_bounding_client_rect();
    TriggerCorner {
        left: rect.left(),
        top: rect.top(),
    }
}

fn is_rtl(element: Option<&Element>) -> bool {
    let Some(element) = element else {
        return false;
    };
    let style = window().get_computed_style(element).ok().flatten();
    let direction = style.and_then(|style| style.get_property_value(DIRECTION).ok());
    direction.as_deref() == Some(RTL)
}

fn composite_orientation_of(orientation: Orientation) -> CompositeOrientation {
    match orientation {
        Orientation::Horizontal => CompositeOrientation::Horizontal,
        Orientation::Vertical => CompositeOrientation::Vertical,
    }
}

fn opened_with_of(reason: OpenChangeReason) -> OpenedWith {
    match reason {
        OpenChangeReason::TriggerHover => OpenedWith::Hover,
        OpenChangeReason::TriggerPress => OpenedWith::Press,
        _ => OpenedWith::Other,
    }
}

fn trigger_attribute_selector() -> String {
    format!("[{TRIGGER_IDENTIFIER}]")
}

fn bool_text(value: bool) -> &'static str {
    match value {
        true => TRUE,
        false => FALSE,
    }
}

fn focus_node(node: NodeRef<leptos::html::Span>) {
    let element = node.get_untracked();
    let Some(element) = element else {
        return;
    };
    let _ = element.focus();
}

fn focus_element(element: Option<HtmlElement>) {
    let Some(element) = element else {
        return;
    };
    let _ = element.focus();
}

fn next_run(run: StoredValue<u64>) -> u64 {
    let number = run.get_value() + 1;
    run.set_value(number);
    number
}

fn is_run(run: StoredValue<u64>, number: u64) -> bool {
    let current = run.try_get_value();
    current == Some(number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    fn menu_seen(probe: OwnerProbe) -> Option<RwSignal<Option<String>>> {
        let seen = probe.read::<NavigationMenuContext>();
        seen.map(|menu| menu.internal_value)
    }

    fn sees_list(probe: OwnerProbe) -> bool {
        let seen = probe.read::<MenuComposite>();
        seen.is_some()
    }

    fn item_seen(probe: OwnerProbe) -> Option<String> {
        let seen = probe.read::<ItemContext>();
        seen.map(|item| item.value)
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {

                <NavigationMenuRoot>{first.keep()}</NavigationMenuRoot>
                <NavigationMenuRoot>{second.keep()}</NavigationMenuRoot>
                {after.keep()}

        };
        let first_seen = menu_seen(first);
        let second_seen = menu_seen(second);
        assert!(first_seen.is_some());
        assert!(second_seen.is_some());
        assert_ne!(first_seen, second_seen);
        assert_eq!(menu_seen(after), None);
    }

    #[test]
    fn list_and_items_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after_item = OwnerProbe::new();
        let after_list = OwnerProbe::new();
        let _view = view! {
            <NavigationMenuRoot>
                <NavigationMenuList>
                    <NavigationMenuItem value="a">{first.keep()}</NavigationMenuItem>
                    <NavigationMenuItem value="b">{second.keep()}</NavigationMenuItem>
                    {after_item.keep()}
                </NavigationMenuList>
                {after_list.keep()}
            </NavigationMenuRoot>
        };
        assert_eq!(item_seen(first), Some("a".to_string()));
        assert_eq!(item_seen(second), Some("b".to_string()));
        assert_eq!(item_seen(after_item), None);
        assert!(sees_list(after_item));
        assert!(!sees_list(after_list));
    }
}
