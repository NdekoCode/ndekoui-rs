use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::tabbable::CANDIDATE_SELECTOR;
use serde::{Deserialize, Serialize};

use crate::id::use_id;

const SCRIPT: &str = include_str!("trigger_focus_guards.js");

#[derive(Clone, PartialEq)]
pub struct TriggerFocusGuardsOptions {
    pub open: bool,
    pub trigger_id: Option<String>,
    pub positioner_id: Option<String>,
    pub popup_id: Option<String>,
    pub on_close: Callback<()>,
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageOptions {
    before_id: String,
    after_id: String,
    trigger_id: Option<String>,
    positioner_id: Option<String>,
    popup_id: Option<String>,
    candidates: &'static str,
}

#[derive(Deserialize)]
#[serde(tag = "m", rename_all = "camelCase")]
enum ScriptMessage {
    Close,
}

#[derive(Clone, Copy)]
pub struct TriggerFocusGuards {
    before: CopyValue<String>,
    after: CopyValue<String>,
    script: CopyValue<Option<Eval>>,
    on_close: CopyValue<Option<Callback<()>>>,
}

impl TriggerFocusGuards {
    pub fn before_id(&self) -> String {
        self.before.cloned()
    }

    pub fn after_id(&self) -> String {
        self.after.cloned()
    }

    fn follow(self, page: Option<PageOptions>) {
        let Some(page) = page else {
            self.stop();
            return;
        };
        let runs = self.script.peek().is_some();
        if runs {
            self.send(&page);
            return;
        }
        self.start(&page);
    }

    fn start(self, page: &PageOptions) {
        let script = document::eval(SCRIPT);
        let _ = script.send(page);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(script, self));
    }

    fn send(self, page: &PageOptions) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(page);
    }

    fn stop(self) {
        let mut stored = self.script;
        let Ok(mut stored) = stored.try_write() else {
            return;
        };
        let script = stored.take();
        let Some(script) = script else {
            return;
        };
        let _ = script.send(());
    }

    fn close(self) {
        let handler = self.on_close.try_peek();
        let Ok(handler) = handler else {
            return;
        };
        let Some(handler) = *handler else {
            return;
        };
        handler.call(());
    }
}

pub fn use_trigger_focus_guards(options: TriggerFocusGuardsOptions) -> TriggerFocusGuards {
    let before_id = use_id();
    let after_id = use_id();
    let before = use_hook(move || CopyValue::new(before_id));
    let after = use_hook(move || CopyValue::new(after_id));
    let script = use_hook(|| CopyValue::new(None));
    let mut on_close = use_hook(|| CopyValue::new(None));
    on_close.set(Some(options.on_close));
    let guards = TriggerFocusGuards {
        before,
        after,
        script,
        on_close,
    };
    let page = page_options_of(guards, options);
    let follow = use_reactive((&page,), move |(page,)| guards.follow(page));
    use_effect(follow);
    use_drop(move || guards.stop());
    guards
}

fn page_options_of(
    guards: TriggerFocusGuards,
    options: TriggerFocusGuardsOptions,
) -> Option<PageOptions> {
    if !options.open {
        return None;
    }
    let page = PageOptions {
        before_id: guards.before_id(),
        after_id: guards.after_id(),
        trigger_id: options.trigger_id,
        positioner_id: options.positioner_id,
        popup_id: options.popup_id,
        candidates: CANDIDATE_SELECTOR,
    };
    Some(page)
}

async fn listen(mut script: Eval, guards: TriggerFocusGuards) {
    loop {
        let received = script.recv::<ScriptMessage>().await;
        match received {
            Ok(ScriptMessage::Close) => guards.close(),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}
