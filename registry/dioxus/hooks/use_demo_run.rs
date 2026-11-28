//! Plays a scripted agent run while its view is on screen, as ndekoui's
//! `useDemoRun`: the script holds its place off screen, and while
//! `hold_while` says the run waits on a person.
//!
//! ```ignore
//! use crate::components::hooks::use_demo_run::{DemoRunOptions, use_demo_run};
//!
//! let options = DemoRunOptions::new(initial()).hold_while(waits_on_approval).loop_after(4000);
//! let demo = use_demo_run(script(), options);
//! rsx! {
//!     div {
//!         "data-ndekoui-autoplay": demo.mark(),
//!         onmounted: move |event| demo.on_mounted(event),
//!         {demo.snapshot.status.clone()}
//!     }
//! }
//! ```

#![allow(dead_code, reason = "a project uses only some of it")]

use dioxus::prelude::*;
use ndekoui_dioxus::autoplay::{Autoplay, AutoplayOptions, use_autoplay};

use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::lib::agent_run::{RunSnapshot, RunStore};

/// How `use_demo_run` plays its script.
#[derive(Clone)]
pub struct DemoRunOptions {
    /// The run the script starts from, and starts again from.
    pub initial: RunSnapshot,
    /// While it returns true (a request waits on a person), the script
    /// holds its place.
    pub hold_while: fn(&RunSnapshot) -> bool,
    /// Starts again from `initial` this long after the last step. Without
    /// it, the run stays at its end.
    pub loop_after: Option<u64>,
}

impl DemoRunOptions {
    /// A script that starts from `initial`, never holds and stays at its
    /// end.
    pub fn new(initial: RunSnapshot) -> Self {
        Self {
            initial,
            hold_while: never_hold,
            loop_after: None,
        }
    }

    /// Holds the script while `hold_while` returns true.
    pub fn hold_while(self, hold_while: fn(&RunSnapshot) -> bool) -> Self {
        Self { hold_while, ..self }
    }

    /// Starts again from the first run `milliseconds` after the last step.
    pub fn loop_after(self, milliseconds: u64) -> Self {
        Self {
            loop_after: Some(milliseconds),
            ..self
        }
    }
}

/// What `use_demo_run` gives: whether the view is on screen, and the
/// scripted run as `use_run_script` gives it. Give the view `mark()` as
/// its `data-ndekoui-autoplay` attribute, and its `onmounted` event.
#[derive(Clone)]
pub struct DemoRun {
    view: Autoplay,
    pub is_in_view: bool,
    pub store: RunStore,
    pub snapshot: RunSnapshot,
    pub restart: Callback<()>,
    pub is_finished: bool,
}

impl DemoRun {
    /// The value of the view's `data-ndekoui-autoplay` attribute, once it
    /// has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        self.view.mark()
    }

    /// Give it the view's `onmounted` event.
    pub fn on_mounted(&self, event: MountedEvent) {
        self.view.on_mounted(event);
    }
}

fn never_hold(_snapshot: &RunSnapshot) -> bool {
    false
}

/// `useDemoRun`: plays `script` while the view that carries `mark()` is on
/// screen and not held by `hold_while`, from `initial`, looping when asked.
pub fn use_demo_run(script: Vec<RunScriptStep>, options: DemoRunOptions) -> DemoRun {
    let DemoRunOptions {
        initial,
        hold_while,
        loop_after,
    } = options;
    // A piece with no steps of its own follows whether the view is on
    // screen, as motion's useInView with an amount of 0.3.
    let follow_only = AutoplayOptions::new().enabled(false);
    let view = use_autoplay(Vec::new(), follow_only);
    let is_in_view = view.is_in_view();
    let is_held = use_signal(|| false);
    let is_free = !is_held();
    let is_active = is_in_view && is_free;
    let run_options = RunScriptOptions {
        initial,
        is_active,
        loop_after,
    };
    let run = use_run_script(script, run_options);
    let should_hold = hold_while(&run.snapshot);
    let follow_hold = use_reactive((&should_hold,), move |(should_hold,)| {
        let mut is_held = is_held;
        let is_same = *is_held.peek() == should_hold;
        if is_same {
            return;
        }
        is_held.set(should_hold);
    });
    use_effect(follow_hold);
    DemoRun {
        view,
        is_in_view,
        store: run.store,
        snapshot: run.snapshot,
        restart: run.restart,
        is_finished: run.is_finished,
    }
}
