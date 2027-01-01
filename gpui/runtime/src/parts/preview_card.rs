//! A card that opens under the pointer, without a style. Several triggers can share one card.

use std::any::Any;
use std::marker::PhantomData;
use std::rc::Rc;

use gpui::{ClickEvent, Role};
pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{Align, Side};

use crate::control;
use crate::control::{FocusEvents, follow, use_focus_events, use_focus_handle};
use crate::hover::{HoverIntent, TriggerProbe, pointer_watch, use_trigger_probe};
use crate::layer::{
    Anchor, BareButton, EXIT_MS, Positioned, PositionerScope, Spot, Stage, button_with_focus,
    floating, is_kept_by, mark_side, parts, use_anchor, use_positioned, use_stage,
};
use crate::prelude::*;

const OPEN_DELAY_MS: u32 = 600;

const CLOSE_DELAY_MS: u32 = 300;

/// What a trigger tells the card.
#[derive(Clone)]
pub struct PreviewCardPayload(Rc<dyn Any>);

impl PreviewCardPayload {
    pub fn new<T: Any>(value: T) -> Self {
        Self(Rc::new(value))
    }

    pub fn get<T: Any + Clone>(&self) -> Option<T> {
        let value = self.0.downcast_ref::<T>();
        value.cloned()
    }
}

impl From<&'static str> for PreviewCardPayload {
    fn from(value: &'static str) -> Self {
        Self::new(value)
    }
}

impl From<String> for PreviewCardPayload {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// Provided by the root to its parts.
#[derive(Clone, Copy, PartialEq)]
pub struct PreviewCardStore {
    pub intent: HoverIntent,
    payload: Signal<Option<PreviewCardPayload>>,
}

impl PreviewCardStore {
    pub fn new(default_open: bool) -> Self {
        Self {
            intent: HoverIntent::new(default_open),
            payload: Signal::new(None),
        }
    }

    pub fn is_open(&self) -> bool {
        self.intent.layer.is_open()
    }

    fn hover(&self, trigger: &CardTrigger) {
        let layer = self.intent.layer;
        let is_shown_here = layer.is_open() && layer.hangs_from(trigger.anchor);
        if is_shown_here {
            return;
        }
        let mut delay = trigger.delay;
        if layer.is_open() {
            delay = 0;
        }
        self.payload.set(trigger.payload.clone());
        self.intent
            .open_after(delay, trigger.close_delay, trigger.anchor);
    }

    fn focus(&self, trigger: &CardTrigger) {
        self.payload.set(trigger.payload.clone());
        self.intent.open_with_focus(trigger.anchor);
    }

    fn leave(&self, anchor: Anchor) {
        let is_shown_here = self.is_open() && self.intent.layer.hangs_from(anchor);
        if is_shown_here {
            self.intent.close(OpenChangeReason::None);
        }
    }
}

/// A card that several triggers share, and what the one it hangs from tells it.
pub struct PreviewCardHandle<P> {
    store: PreviewCardStore,
    payload_type: PhantomData<fn() -> P>,
}

impl<P> Clone for PreviewCardHandle<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for PreviewCardHandle<P> {}

impl<P> PartialEq for PreviewCardHandle<P> {
    fn eq(&self, other: &Self) -> bool {
        self.store == other.store
    }
}

impl<P: Any + Clone> PreviewCardHandle<P> {
    pub fn payload(&self) -> Option<P> {
        let payload = self.store.payload.read();
        let payload = payload.as_ref()?;
        payload.get::<P>()
    }

    pub fn is_open(&self) -> bool {
        self.store.is_open()
    }

    pub fn close(&self) {
        self.store.intent.close(OpenChangeReason::ImperativeAction);
    }
}

impl<P> From<PreviewCardHandle<P>> for PreviewCardStore {
    fn from(handle: PreviewCardHandle<P>) -> Self {
        handle.store
    }
}

#[track_caller]
pub fn use_preview_card_handle<P: Any + Clone>(
    window: &mut Window,
    cx: &mut App,
) -> PreviewCardHandle<P> {
    use_hook(window, cx, || PreviewCardHandle {
        store: PreviewCardStore::new(false),
        payload_type: PhantomData,
    })
}

control! {
    PreviewCardRoot as "preview-card" {
        props { default_open: bool = false }
        options {
            open: bool,
            handle: PreviewCardStore,
        }
        events { on_open_change((bool, OpenChangeReason)) }
    }
}

impl RenderOnce for PreviewCardRoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let own = use_hook(window, cx, || PreviewCardStore::new(default_open));
        let store = self.handle.unwrap_or(own);
        store.intent.layer.follow(self.open, self.on_open_change);
        use_drop(window, cx, move || store.intent.stop_timer());
        provide(store, parts(self.children))
    }
}

#[derive(Clone)]
struct CardTrigger {
    anchor: Anchor,
    payload: Option<PreviewCardPayload>,
    delay: u32,
    close_delay: u32,
}

control! {
    PreviewCardTrigger as "preview-card-trigger" {
        props {
            delay: u32 = OPEN_DELAY_MS,
            close_delay: u32 = CLOSE_DELAY_MS,
        }
        options {
            handle: PreviewCardStore,
            payload: PreviewCardPayload,
        }
        texts { href, target, rel }
        events {
            on_click(ClickEvent),
            on_focus(()),
            on_blur(()),
        }
    }
}

impl RenderOnce for PreviewCardTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let around = try_use_context::<PreviewCardStore>(window, cx);
        let store = self.handle.or(around);
        let store = store.expect("a trigger is drawn inside PreviewCardRoot or has a handle");
        let intent = store.intent;
        let layer = intent.layer;
        let anchor = use_anchor(window, cx, layer);
        use_drop(window, cx, move || store.leave(anchor));
        let trigger = CardTrigger {
            anchor,
            payload: self.payload,
            delay: self.delay,
            close_delay: self.close_delay,
        };
        let hovered = trigger.clone();
        let probe = TriggerProbe {
            anchor,
            on_hover: Rc::new(move |is_over| {
                if is_over {
                    store.hover(&hovered);
                    return;
                }
                intent.leave_trigger();
            }),
            on_press: Rc::new(|| {}),
        };
        let probe = use_trigger_probe(window, cx, probe);
        let focus = use_focus_handle(window, cx);
        let is_keyboard = window.last_input_was_keyboard();
        let on_focus = self.on_focus;
        let on_blur = self.on_blur;
        let events = FocusEvents {
            on_focus: Some(Callback::new(move |()| {
                if let Some(on_focus) = &on_focus {
                    on_focus.call(());
                }
                if is_keyboard {
                    store.focus(&trigger);
                }
            })),
            on_blur: Some(Callback::new(move |()| {
                if let Some(on_blur) = &on_blur {
                    on_blur.call(());
                }
                if layer.hangs_from(anchor) {
                    intent.close(OpenChangeReason::TriggerFocus);
                }
            })),
            on_mounted: None,
        };
        use_focus_events(window, cx, &focus, events);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Link);
        let link = BareButton {
            attributes,
            look: cn([Look::new().cursor_pointer(), self.look]),
            disabled: false,
            focusable_when_disabled: false,
        };
        let on_click = self.on_click;
        let href = self.href;
        let link = button_with_focus(window, cx, link, &focus, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if !is_kept {
                follow(href.as_deref(), cx);
            }
        });
        let is_open = layer.is_open() && layer.hangs_from(anchor);
        link.data("popup-open", is_open)
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .children(self.children)
            .child(probe)
    }
}

control! { PreviewCardPortal as "preview-card-portal" {} }

impl RenderOnce for PreviewCardPortal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store = use_context::<PreviewCardStore>(window, cx);
        let stage = use_stage(window, cx, store.is_open(), EXIT_MS);
        if !stage.is_mounted {
            return floating(None).into_any_element();
        }
        provide(stage, parts(self.children)).into_any_element()
    }
}

control! {
    PreviewCardPositioner as "preview-card-positioner" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 0.0,
            align: Align = Align::Center,
            align_offset: f64 = 0.0,
            glide_ms: u64 = 0,
        }
    }
}

impl RenderOnce for PreviewCardPositioner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store = use_context::<PreviewCardStore>(window, cx);
        let positioned = Positioned {
            anchor: None,
            spot: Spot {
                side: self.side,
                side_offset: self.side_offset,
                align: self.align,
                align_offset: self.align_offset,
                turns_sideways: true,
                ..Spot::default()
            },
            glide_ms: self.glide_ms,
            attributes: self.attributes,
            look: self.look,
            children: self.children,
        };
        use_positioned(window, cx, store.intent.layer, positioned)
    }
}

control! { PreviewCardPopup as "preview-card-popup" {} }

impl RenderOnce for PreviewCardPopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store = use_context::<PreviewCardStore>(window, cx);
        let stage = use_context::<Stage>(window, cx);
        let placed = use_context::<PositionerScope>(window, cx);
        let layer = store.intent.layer;
        let look = cn([layer.origin(), self.look]);
        let popup = self
            .attributes
            .draw(look)
            .children(self.children)
            .child(pointer_watch(store.intent));
        let popup = mark_side(popup, layer, placed);
        stage.mark(popup, layer.is_open())
    }
}
