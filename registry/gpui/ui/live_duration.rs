use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};

const TICK_MS: u64 = 100;

/// Stops the clocks below while it is closed.
pub struct ClockGate {
    key: Key,
    is_active: Option<bool>,
    children: Vec<AnyElement>,
}

component!(ClockGate);
ndekoui_gpui::default_new!(ClockGate);

#[allow(dead_code, reason = "a project may never stop its clocks")]
impl ClockGate {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: None,
            children: Vec::new(),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = Some(is_active);
        self
    }
}

impl ParentElement for ClockGate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// The gate takes no place around its only child.
fn one_element(mut children: Vec<AnyElement>) -> AnyElement {
    let is_alone = children.len() == 1;
    if is_alone {
        return children.remove(0);
    }
    div().children(children).into_any_element()
}

impl RenderOnce for ClockGate {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = one_element(self.children);
        let asked = self.is_active.unwrap_or(true);
        let is_open = use_signal(window, cx, || asked);
        let has_changed = *is_open.peek() != asked;
        if has_changed {
            is_open.set(asked);
        }
        if self.is_active.is_none() {
            return content;
        }
        provide(ClockGateContext(is_open.into()), content).into_any_element()
    }
}

#[track_caller]
pub fn use_live_now(
    window: &mut Window,
    cx: &mut App,
    interval_ms: u64,
    is_running: bool,
) -> ReadSignal<f64> {
    use_now(window, cx, interval_ms, is_running)
}

pub struct LiveDuration {
    key: Key,
    item: Option<Timespan>,
    is_running: bool,
    look: Look,
}

component!(LiveDuration);
ndekoui_gpui::default_new!(LiveDuration);

#[allow(dead_code, reason = "a project uses only some of them")]
impl LiveDuration {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            item: None,
            is_running: false,
            look: Look::new(),
        }
    }

    pub fn item(mut self, item: Timespan) -> Self {
        self.item = Some(item);
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for LiveDuration {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let now = use_live_now(window, cx, TICK_MS, self.is_running);
        let time = now.get();
        let text = self
            .item
            .map(|item| format_duration(elapsed_of(item, time)));
        div()
            .look(cn([Look::new().tabular(), self.look]))
            .children(text)
    }
}
