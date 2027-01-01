use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};

const TICK_MS: u64 = 100;

/// Stops the clocks below while it is closed.
pub struct ClockGate {
    key: Key,
    is_active: Option<ReadSignal<bool>>,
    children: Vec<AnyElement>,
}

component!(ClockGate);

#[allow(dead_code, reason = "a project may never stop its clocks")]
impl ClockGate {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: None,
            children: Vec::new(),
        }
    }

    pub fn is_active(mut self, is_active: ReadSignal<bool>) -> Self {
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
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let content = one_element(self.children);
        let Some(is_active) = self.is_active else {
            return content;
        };
        provide(ClockGateContext(is_active), content).into_any_element()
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

#[allow(dead_code, reason = "a project uses only some of them")]
impl LiveDuration {
    #[track_caller]
    #[allow(clippy::new_without_default)]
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
