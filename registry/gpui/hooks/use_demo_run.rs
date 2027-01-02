#![allow(dead_code, reason = "a project uses only some of it")]

use ndekoui_gpui::autoplay::{Autoplay, AutoplayOptions, use_autoplay};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::lib::agent_run::{RunSnapshot, RunStore};

#[derive(Clone)]
pub struct DemoRunOptions {
    pub initial: RunSnapshot,
    pub hold_while: fn(&RunSnapshot) -> bool,
    pub loop_after: Option<u64>,
}

impl DemoRunOptions {
    pub fn new(initial: RunSnapshot) -> Self {
        Self {
            initial,
            hold_while: never_hold,
            loop_after: None,
        }
    }

    pub fn hold_while(self, hold_while: fn(&RunSnapshot) -> bool) -> Self {
        Self { hold_while, ..self }
    }

    pub fn loop_after(self, milliseconds: u64) -> Self {
        Self {
            loop_after: Some(milliseconds),
            ..self
        }
    }
}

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
    /// Goes in the piece, as one of its children: it tells when the piece is in view.
    pub fn probe(&self) -> impl IntoElement + use<> {
        self.view.probe()
    }
}

fn never_hold(_snapshot: &RunSnapshot) -> bool {
    false
}

#[track_caller]
pub fn use_demo_run(
    window: &mut Window,
    cx: &mut App,
    script: Vec<RunScriptStep>,
    options: DemoRunOptions,
) -> DemoRun {
    let DemoRunOptions {
        initial,
        hold_while,
        loop_after,
    } = options;
    let follow_only = AutoplayOptions::new().enabled(false);
    let view = use_autoplay(window, cx, Vec::new(), follow_only);
    let is_in_view = view.is_in_view();
    let is_held = use_signal(window, cx, || false);
    let is_free = !is_held.get();
    let run_options = RunScriptOptions {
        initial,
        is_active: is_in_view && is_free,
        loop_after,
    };
    let run = use_run_script(window, cx, script, run_options);
    let should_hold = hold_while(&run.snapshot);
    use_reactive_effect(window, cx, should_hold, move |should_hold| {
        let is_same = *is_held.peek() == should_hold;
        if !is_same {
            is_held.set(should_hold);
        }
    });
    DemoRun {
        view,
        is_in_view,
        store: run.store,
        snapshot: run.snapshot,
        restart: run.restart,
        is_finished: run.is_finished,
    }
}
