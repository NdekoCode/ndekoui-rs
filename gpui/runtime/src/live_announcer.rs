use gpui::accesskit::{Live, Node};
use gpui::prelude::*;
use gpui::{
    App, Bounds, ElementId, Empty, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, RenderOnce, Role, SharedString, Window, div,
};

use crate::component;
use crate::component::Key;
use crate::effect::start_timeout;
use crate::state::Signal;
use crate::state::owner;

pub const DEFAULT_TIMEOUT_MS: u64 = 7000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Politeness {
    Assertive,
    Polite,
}

#[derive(Clone)]
struct Message {
    number: u64,
    text: SharedString,
    politeness: Politeness,
}

#[derive(Default)]
struct Log {
    messages: Vec<Message>,
    last_number: u64,
}

thread_local! {
    static LOG: Signal<Log> = Signal::new_detached(Log::default());
}

fn log() -> Signal<Log> {
    LOG.with(|log| *log)
}

/// Has a screen reader say the message. The window must draw a [`LiveAnnouncer`].
pub fn announce(message: &str, politeness: Politeness, timeout_ms: u64) {
    if message.is_empty() {
        return;
    }
    let text = SharedString::from(message.to_string());
    let number = log().with_mut(|log| {
        log.last_number += 1;
        let number = log.last_number;
        log.messages.push(Message {
            number,
            text,
            politeness,
        });
        number
    });
    // The message outlives the component that wrote it.
    owner::enter(None, || {
        start_timeout(move || forget(number), timeout_ms);
    });
}

fn forget(number: u64) {
    log().with_mut(|log| log.messages.retain(|message| message.number != number));
}

pub fn clear_announcer(politeness: Politeness) {
    log().with_mut(|log| {
        log.messages
            .retain(|message| message.politeness != politeness);
    });
}

/// The invisible messages that `announce` writes. One per window, under its root.
pub struct LiveAnnouncer {
    key: Key,
}

component!(LiveAnnouncer);

impl LiveAnnouncer {
    #[allow(clippy::new_without_default)]
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LiveAnnouncer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let messages = log().read().messages.clone();
        div().absolute().children(messages.into_iter().map(Spoken))
    }
}

struct Spoken(Message);

impl Element for Spoken {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::from(self.0.number))
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        Some(Role::Log)
    }

    fn write_a11y_info(&self, node: &mut Node) {
        let live = match self.0.politeness {
            Politeness::Assertive => Live::Assertive,
            Politeness::Polite => Live::Polite,
        };
        node.set_live(live);
        node.set_label(self.0.text.to_string());
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        Empty.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}
