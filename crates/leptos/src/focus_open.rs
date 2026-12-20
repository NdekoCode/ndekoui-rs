use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::focus_open::{FocusOpen, FocusVerdict, SettledBlur, TriggerFocus};
use ndekoui_core::hover_intent::{TRIGGER_DISABLED_ATTRIBUTE, TriggerId};
use ndekoui_core::popup::OpenChangeReason;
use web_sys::{Element, Event, EventTarget, FocusEvent};

use crate::listener::{BUBBLE, CAPTURE, Listener};

const TYPEABLE_SELECTOR: &str = "input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";
const FOCUS_VISIBLE: &str = ":focus-visible";
const FOCUS_GUARD_ATTRIBUTE: &str = "data-base-ui-focus-guard";
const OUTSIDE_GUARD: &str = "outside";
const DATA_TYPE: &str = "data-type";

#[derive(Clone, Copy)]
pub struct FocusOpenOptions {
    pub enabled: Signal<bool>,
    pub delay: Signal<u32>,
    pub open: Signal<bool>,
    pub trigger: Signal<Option<TriggerId>>,
    pub popup: Signal<Option<Element>, LocalStorage>,
    pub on_open: Callback<TriggerId>,
    pub on_close: Callback<()>,
}

impl FocusOpenOptions {
    pub fn new(on_open: Callback<TriggerId>, on_close: Callback<()>) -> Self {
        Self {
            enabled: Signal::stored(true),
            delay: Signal::stored(0),
            open: Signal::stored(false),
            trigger: Signal::stored(None),
            popup: Signal::stored_local(None),
            on_open,
            on_close,
        }
    }
}

struct FocusTrigger {
    id: TriggerId,
    element: Element,
    timer: Option<TimeoutHandle>,
    _listeners: Vec<Listener>,
}

struct FocusPage {
    decision: FocusOpen,
    triggers: Vec<FocusTrigger>,
    window_listeners: Vec<Listener>,
    keyboard_modality: bool,
}

#[derive(Clone, Copy)]
pub struct FocusOpening {
    options: FocusOpenOptions,
    page: StoredValue<FocusPage, LocalStorage>,
}

pub fn use_focus_open(options: FocusOpenOptions) -> FocusOpening {
    let page = FocusPage {
        decision: FocusOpen::new(),
        triggers: Vec::new(),
        window_listeners: Vec::new(),
        keyboard_modality: true,
    };
    let page = StoredValue::new_local(page);
    let focus = FocusOpening { options, page };
    Effect::new(move |_| {
        let is_enabled = options.enabled.get();
        let listeners = focus.window_listeners(is_enabled);
        page.update_value(|page| {
            page.window_listeners = listeners;
        });
    });
    on_cleanup(move || {
        let _ = page.try_update_value(|page| {
            page.window_listeners.clear();
            for trigger in page.triggers.iter_mut() {
                clear_timer(&mut trigger.timer);
            }
            page.triggers.clear();
        });
    });
    focus
}

impl FocusOpening {
    pub fn add_trigger(&self, id: TriggerId, element: Element) {
        let listeners = self.listen_to_trigger(id, &element);
        let entry = FocusTrigger {
            id,
            element,
            timer: None,
            _listeners: listeners,
        };
        let replaced = self.page.try_update_value(|page| {
            let index = page.triggers.iter().position(|trigger| trigger.id == id);
            let removed = index.map(|index| page.triggers.remove(index));
            page.triggers.push(entry);
            removed
        });
        drop(replaced);
    }

    pub fn remove_trigger(&self, id: TriggerId) {
        let removed = self.page.try_update_value(|page| {
            let index = page.triggers.iter().position(|trigger| trigger.id == id);
            let mut removed = index.map(|index| page.triggers.remove(index));
            if let Some(trigger) = removed.as_mut() {
                clear_timer(&mut trigger.timer);
            }
            removed
        });
        drop(removed);
    }

    pub fn open_changed(&self, reason: OpenChangeReason) {
        let trigger = self.options.trigger.try_get_untracked().flatten();
        let _ = self.page.try_update_value(|page| {
            page.decision.open_changed(reason, trigger);
        });
    }

    fn listen_to_trigger(&self, id: TriggerId, element: &Element) -> Vec<Listener> {
        let focus = *self;
        let target: &EventTarget = element.as_ref();
        vec![
            Listener::new(target, "focusin", BUBBLE, move |event| {
                focus.trigger_focused(id, &event);
            }),
            Listener::new(target, "focusout", BUBBLE, move |event| {
                focus.trigger_blurred(id, &event);
            }),
            Listener::new(target, "mouseleave", BUBBLE, move |_| {
                let _ = focus.page.try_update_value(|page| {
                    page.decision.pointer_left();
                });
            }),
        ]
    }

    fn window_listeners(&self, is_enabled: bool) -> Vec<Listener> {
        if !is_enabled {
            return Vec::new();
        }
        let focus = *self;
        let window = window();
        let target: &EventTarget = window.as_ref();
        let mut listeners = vec![Listener::new(target, "blur", BUBBLE, move |_| {
            focus.window_blurred();
        })];
        let is_mac_safari = is_mac_safari();
        if !is_mac_safari {
            return listeners;
        }
        listeners.push(Listener::new(target, "keydown", CAPTURE, move |_| {
            focus.set_keyboard_modality(true);
        }));
        listeners.push(Listener::new(target, "pointerdown", CAPTURE, move |_| {
            focus.set_keyboard_modality(false);
        }));
        listeners
    }

    fn set_keyboard_modality(&self, is_keyboard: bool) {
        let _ = self.page.try_update_value(|page| {
            page.keyboard_modality = is_keyboard;
        });
    }

    fn window_blurred(&self) {
        let is_open = self.options.open.try_get_untracked().unwrap_or_default();
        let trigger = self.options.trigger.try_get_untracked().flatten();
        let focused_trigger = trigger.filter(|id| self.has_focus(*id));
        let _ = self.page.try_update_value(|page| {
            page.decision.window_blurred(is_open, focused_trigger);
        });
    }

    fn has_focus(&self, id: TriggerId) -> bool {
        let element = self.element_of(id);
        let Some(element) = element else {
            return false;
        };
        let focused = document().active_element();
        is_same(focused.as_ref(), Some(&element))
    }

    fn element_of(&self, id: TriggerId) -> Option<Element> {
        let found = self.page.try_with_value(|page| {
            let trigger = page.triggers.iter().find(|trigger| trigger.id == id);
            trigger.map(|trigger| trigger.element.clone())
        });
        found.flatten()
    }

    fn trigger_focused(&self, id: TriggerId, event: &Event) {
        let is_enabled = self.options.enabled.try_get_untracked().unwrap_or_default();
        let is_disabled_trigger = self.is_disabled_trigger(id);
        if !is_enabled || is_disabled_trigger {
            return;
        }
        let related = related_element_of(event);
        let is_visible = self.is_keyboard_focus(event, related.as_ref());
        let from_enabled_trigger = self.is_inside_enabled_trigger(related.as_ref());
        let is_open = self.options.open.try_get_untracked().unwrap_or_default();
        let focus = TriggerFocus {
            trigger: id,
            is_visible,
            from_enabled_trigger,
            is_open,
        };
        let delay = self.options.delay.try_get_untracked().unwrap_or_default();
        let verdict = self
            .page
            .try_update_value(|page| page.decision.focused(focus, delay));
        let Some(verdict) = verdict else {
            return;
        };
        match verdict {
            FocusVerdict::Ignore => {}
            FocusVerdict::Open => self.options.on_open.run(id),
            FocusVerdict::OpenAfter(delay) => self.start_timer(id, delay, true),
        }
    }

    fn trigger_blurred(&self, id: TriggerId, event: &Event) {
        let is_enabled = self.options.enabled.try_get_untracked().unwrap_or_default();
        let is_disabled_trigger = self.is_disabled_trigger(id);
        if !is_enabled || is_disabled_trigger {
            return;
        }
        let _ = self.page.try_update_value(|page| {
            page.decision.blurred();
        });
        let related = related_element_of(event);
        let moved_to_guard = related.as_ref().is_some_and(is_outside_focus_guard);
        let focus = *self;
        let settle = move || {
            focus.blur_settled(related.as_ref(), moved_to_guard);
        };
        self.start_settle(id, settle);
    }

    fn blur_settled(&self, related: Option<&Element>, moved_to_guard: bool) {
        let trigger = self.options.trigger.try_get_untracked().flatten();
        let reference = trigger.and_then(|id| self.element_of(id));
        let focused = document().active_element();
        let is_reference_focused = is_same(focused.as_ref(), reference.as_ref());
        let left_page = related.is_none() && is_reference_focused;
        let popup = self.options.popup.try_get_untracked().flatten();
        let in_popup = contains(popup.as_ref(), focused.as_ref());
        let in_reference = contains(reference.as_ref(), focused.as_ref());
        let stays_inside = in_popup || in_reference || moved_to_guard;
        let next_focused = related.cloned().or(focused);
        let onto_enabled_trigger = self.is_inside_enabled_trigger(next_focused.as_ref());
        let blur = SettledBlur {
            left_page,
            stays_inside,
            onto_enabled_trigger,
        };
        let closes = self
            .page
            .try_with_value(|page| page.decision.blur_settled(blur));
        let closes = closes.unwrap_or_default();
        if closes {
            self.options.on_close.run(());
        }
    }

    fn start_timer(&self, id: TriggerId, delay: u32, opens: bool) {
        let focus = *self;
        let run = move || {
            focus.forget_timer(id);
            let may_open = focus
                .page
                .try_with_value(|page| page.decision.delay_ended())
                .unwrap_or_default();
            if opens && may_open {
                focus.options.on_open.run(id);
            }
        };
        self.set_timer(id, delay, run);
    }

    fn start_settle(&self, id: TriggerId, settle: impl FnOnce() + 'static) {
        let focus = *self;
        let run = move || {
            focus.forget_timer(id);
            settle();
        };
        self.set_timer(id, 0, run);
    }

    fn set_timer(&self, id: TriggerId, delay: u32, run: impl FnOnce() + 'static) {
        let duration = std::time::Duration::from_millis(u64::from(delay));
        let handle = set_timeout_with_handle(run, duration).ok();
        let _ = self.page.try_update_value(|page| {
            let trigger = page.triggers.iter_mut().find(|trigger| trigger.id == id);
            let Some(trigger) = trigger else {
                return;
            };
            clear_timer(&mut trigger.timer);
            trigger.timer = handle;
        });
    }

    fn forget_timer(&self, id: TriggerId) {
        let _ = self.page.try_update_value(|page| {
            let trigger = page.triggers.iter_mut().find(|trigger| trigger.id == id);
            if let Some(trigger) = trigger {
                trigger.timer = None;
            }
        });
    }

    fn is_disabled_trigger(&self, id: TriggerId) -> bool {
        let element = self.element_of(id);
        element.is_some_and(|element| element.has_attribute(TRIGGER_DISABLED_ATTRIBUTE))
    }

    fn is_keyboard_focus(&self, event: &Event, related: Option<&Element>) -> bool {
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(target) = target else {
            return true;
        };
        let is_from_outside = related.is_none();
        let reads_modality = is_from_outside && is_mac_safari();
        if !reads_modality {
            return matches_focus_visible(&target);
        }
        let keyboard_modality = self
            .page
            .try_with_value(|page| page.keyboard_modality)
            .unwrap_or_default();
        let is_typeable = target.matches(TYPEABLE_SELECTOR).unwrap_or_default();
        keyboard_modality || is_typeable
    }

    fn is_inside_enabled_trigger(&self, target: Option<&Element>) -> bool {
        let Some(target) = target else {
            return false;
        };
        let holder = self.page.try_with_value(|page| {
            let exact = page
                .triggers
                .iter()
                .find(|trigger| &trigger.element == target);
            let holding = page
                .triggers
                .iter()
                .find(|trigger| trigger.element.contains(Some(target.as_ref())));
            let found = exact.or(holding);
            found.map(|trigger| trigger.element.clone())
        });
        let Some(Some(holder)) = holder else {
            return false;
        };
        !holder.has_attribute(TRIGGER_DISABLED_ATTRIBUTE)
    }
}

fn clear_timer(timer: &mut Option<TimeoutHandle>) {
    let Some(handle) = timer.take() else {
        return;
    };
    handle.clear();
}

fn related_element_of(event: &Event) -> Option<Element> {
    let focus_event = event.dyn_ref::<FocusEvent>()?;
    let related = focus_event.related_target()?;
    related.dyn_into::<Element>().ok()
}

fn is_outside_focus_guard(element: &Element) -> bool {
    let is_guard = element.has_attribute(FOCUS_GUARD_ATTRIBUTE);
    let data_type = element.get_attribute(DATA_TYPE);
    let is_outside = data_type.as_deref() == Some(OUTSIDE_GUARD);
    is_guard && is_outside
}

fn matches_focus_visible(element: &Element) -> bool {
    let matched = element.matches(FOCUS_VISIBLE);
    matched.unwrap_or(true)
}

fn contains(holder: Option<&Element>, element: Option<&Element>) -> bool {
    let (Some(holder), Some(element)) = (holder, element) else {
        return false;
    };
    holder.contains(Some(element.as_ref()))
}

fn is_same(first: Option<&Element>, second: Option<&Element>) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return false;
    };
    first == second
}

fn is_mac_safari() -> bool {
    let is_webkit = web_sys::css::supports_with_value("-webkit-backdrop-filter", "none");
    let is_webkit = is_webkit.unwrap_or_default();
    if !is_webkit {
        return false;
    }
    let navigator = window().navigator();
    let platform = navigator.platform().unwrap_or_default();
    let platform = platform.to_lowercase();
    let is_mac_platform = platform.starts_with("mac");
    let touch_points = navigator.max_touch_points();
    let is_ipad = platform == "macintel" && touch_points > 1;
    is_mac_platform && !is_ipad
}
