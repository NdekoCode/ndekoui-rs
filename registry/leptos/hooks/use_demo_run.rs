#![allow(dead_code, reason = "a project uses only some of it")]

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::lib::agent_run::{RunSnapshot, RunStore};

const IN_VIEW_AMOUNT: f64 = 0.3;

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
pub struct DemoRun<E: ElementType> {
    pub node_ref: NodeRef<E>,
    pub is_in_view: Signal<bool>,
    pub store: RunStore,
    pub snapshot: Signal<RunSnapshot>,
    pub restart: Callback<()>,
    pub is_finished: Signal<bool>,
}

fn never_hold(_snapshot: &RunSnapshot) -> bool {
    false
}

pub fn use_demo_run<E>(script: Vec<RunScriptStep>, options: DemoRunOptions) -> DemoRun<E>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let DemoRunOptions {
        initial,
        hold_while,
        loop_after,
    } = options;
    let node_ref = NodeRef::<E>::new();
    let is_in_view = use_in_view(node_ref, IN_VIEW_AMOUNT);
    let is_held = RwSignal::new(false);
    let is_active = Signal::derive(move || {
        let is_shown = is_in_view.get();
        let is_free = !is_held.get();
        is_shown && is_free
    });
    let run_options = RunScriptOptions {
        initial,
        is_active,
        loop_after,
    };
    let run = use_run_script(script, run_options);
    let snapshot = run.snapshot;
    Effect::new(move |_| {
        let should_hold = snapshot.with(hold_while);
        let is_same = is_held.get_untracked() == should_hold;
        if is_same {
            return;
        }
        is_held.set(should_hold);
    });
    DemoRun {
        node_ref,
        is_in_view,
        store: run.store,
        snapshot,
        restart: run.restart,
        is_finished: run.is_finished,
    }
}
