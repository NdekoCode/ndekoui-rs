//! Plays a scripted agent run while its view is on screen, as ndekoui's
//! `useDemoRun`: the script holds its place off screen, and while
//! `hold_while` says the run waits on a person.
//!
//! ```ignore
//! use crate::components::hooks::use_demo_run::{DemoRun, DemoRunOptions, use_demo_run};
//!
//! let options = DemoRunOptions::new(initial()).hold_while(waits_on_approval).loop_after(4000);
//! let DemoRun { node_ref, snapshot, .. } = use_demo_run::<Div>(script(), options);
//! view! { <div node_ref=node_ref>{move || snapshot.get().status}</div> }
//! ```

#![allow(dead_code, reason = "a project uses only some of it")]

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::lib::agent_run::{RunSnapshot, RunStore};

/// How much of the view must be on screen for the script to play.
const IN_VIEW_AMOUNT: f64 = 0.3;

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

/// What `use_demo_run` gives: the view's node, whether it is on screen,
/// and the scripted run as `use_run_script` gives it.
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

/// `useDemoRun`: plays `script` while the view `node_ref` holds is on
/// screen and not held by `hold_while`, from `initial`, looping when asked.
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
