use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::motion::{Reveal, RevealPhase, ScrollOffset, SpringOptions};

use super::script::{PageScript, use_page_script};

const TOOLS: &str = include_str!("scroll.js");
const NEEDS_CONTAINER: &str = "if (!container) {\n  return;\n}\n";
const CONTAINER_SLOT: &str = "__CONTAINER__";
const REST_DELTA: f64 = 0.001;
const REST_SPEED: f64 = 0.01;

static NEXT_CONTAINER: AtomicU64 = AtomicU64::new(0);

fn next_container_number() -> u64 {
    NEXT_CONTAINER.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq)]
pub struct ScrollContainer {
    number: u64,
    is_mounted: Signal<bool>,
}

impl ScrollContainer {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let mark = self.number.to_string();
        Some(mark)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

pub fn use_scroll_container() -> ScrollContainer {
    let number = use_hook(next_container_number);
    let is_mounted = use_signal(|| false);
    ScrollContainer { number, is_mounted }
}

pub fn scroll_script(container: Option<ScrollContainer>, body: &str) -> String {
    let Some(container) = container else {
        let tools = TOOLS.replace(CONTAINER_SLOT, "null");
        return format!("{tools}{body}");
    };
    let Some(mark) = container.mark() else {
        return String::new();
    };
    let found = format!("document.querySelector('[data-ndekoui-scroll=\"{mark}\"]')");
    let tools = TOOLS.replace(CONTAINER_SLOT, &found);
    format!("{tools}{NEEDS_CONTAINER}{body}")
}

pub fn offset_literal(offset: ScrollOffset) -> String {
    format!("{offset:?}")
}

pub fn spring_literal(options: &SpringOptions) -> String {
    let [stiffness, damping, mass] = options.physics();
    let rest_delta = options.rest_delta.unwrap_or(REST_DELTA);
    let rest_speed = options.rest_speed.unwrap_or(REST_SPEED);
    format!(
        "{{ stiffness: {stiffness}, damping: {damping}, mass: {mass}, restDelta: {rest_delta}, restSpeed: {rest_speed} }}"
    )
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct InViewOptions {
    pub root: Option<ScrollContainer>,
    pub margin: Option<&'static str>,
    pub amount: f64,
    pub once: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct ElementInView {
    page: PageScript,
    is_in_view: Signal<bool>,
}

impl ElementInView {
    pub fn mark(&self) -> Option<String> {
        self.page.mark()
    }

    pub fn on_mounted(&self, event: MountedEvent) {
        self.page.on_mounted(event);
    }

    pub fn is_in_view(&self) -> bool {
        let is_in_view = self.is_in_view;
        is_in_view()
    }
}

pub fn use_in_view_within(options: InViewOptions) -> ElementInView {
    let mut is_in_view = use_signal(|| false);
    let margin = options.margin.unwrap_or("0px");
    let amount = options.amount;
    let once = options.once;
    let body = format!(
        "watchView(element, {{ root: container, margin: {margin:?}, amount: {amount}, once: {once} }}, (isInView) => dioxus.send(isInView));"
    );
    let source = scroll_script(options.root, &body);
    let page = use_page_script(&source, move |shows: bool| is_in_view.set(shows));
    ElementInView { page, is_in_view }
}

pub fn use_reveal(reveal: &Reveal, is_visible: bool) -> String {
    let mut phase = use_hook(|| CopyValue::new(RevealPhase::default()));
    let last = *phase.peek();
    let next = last.next(is_visible);
    if next != last {
        phase.set(next);
    }
    reveal.style(next)
}
