use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

use super::data::QUESTIONS;

const ANCHOR_PREFIX: &str = "faq-";

pub fn anchor_of(question_id: &str) -> String {
    format!("{ANCHOR_PREFIX}{question_id}")
}

fn question_id_of_hash(hash: &str) -> Option<&'static str> {
    let anchor = hash.replacen('#', "", 1);
    let found = QUESTIONS
        .iter()
        .find(|question| anchor_of(question.id) == anchor);
    found.map(|question| question.id)
}

pub async fn link_of(question_id: &str) -> Option<String> {
    let script = link_script();
    let anchor = anchor_of(question_id);
    let _ = script.send(anchor);
    let answer = script.recv::<String>().await;
    answer.ok()
}

async fn follow_hash(script: Script, hash: Signal<String>) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(next) = received else {
            return;
        };
        hash.set(next);
    }
}

fn stop_following(script: CopyValue<Option<Script>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

#[track_caller]
pub fn use_linked_question(window: &mut Window, cx: &mut App) -> Option<&'static str> {
    let hash = use_signal(window, cx, String::new);
    let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
    use_effect(window, cx, {
        let hash = hash.clone();
        let script = script.clone();
        move || {
            let running = follow_hash_script();
            spawn(follow_hash(running, hash));
            script.set(Some(running));
        }
    });
    use_drop(window, cx, move || stop_following(script));
    let current = hash();
    question_id_of_hash(&current)
}

/// An app has no address: nothing is linked to.
fn follow_hash_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(String::new());
        let _ = item.recv::<()>().await;
    })
}

fn link_script() -> Script {
    Script::run(|item| async move {
        if let Ok(anchor) = item.recv::<String>().await {
            let _ = item.send(format!("#{anchor}"));
        }
    })
}
