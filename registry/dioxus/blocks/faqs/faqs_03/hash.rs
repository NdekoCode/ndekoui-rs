use dioxus::document::Eval;
use dioxus::prelude::*;

use super::data::QUESTIONS;

const ANCHOR_PREFIX: &str = "faq-";

const FOLLOW_HASH: &str = r#"
const send = () => dioxus.send(window.location.hash);
send();
window.addEventListener("hashchange", send);
await dioxus.recv();
window.removeEventListener("hashchange", send);
"#;

const LINK: &str = r#"
const anchor = await dioxus.recv();
const { origin, pathname } = window.location;
dioxus.send(`${origin}${pathname}#${anchor}`);
"#;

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
    let mut script = document::eval(LINK);
    let anchor = anchor_of(question_id);
    let _ = script.send(anchor);
    let answer = script.recv::<String>().await;
    answer.ok()
}

async fn follow_hash(mut script: Eval, mut hash: Signal<String>) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(next) = received else {
            return;
        };
        hash.set(next);
    }
}

fn stop_following(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

pub fn use_linked_question() -> Option<&'static str> {
    let hash = use_signal(String::new);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    use_effect(move || {
        let running = document::eval(FOLLOW_HASH);
        spawn(follow_hash(running, hash));
        script.set(Some(running));
    });
    use_drop(move || stop_following(script));
    let current = hash();
    question_id_of_hash(&current)
}
