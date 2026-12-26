use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::serde::de::DeserializeOwned;

const MARK_SLOT: &str = "__MARK__";
const BODY_SLOT: &str = "__BODY__";
const CLOSE: &str = "close";

const RUN: &str = r#"
await new Promise(requestAnimationFrame);
const host = document.querySelector(`[data-ndekoui-effect="__MARK__"]`);
if (!host) {
  return;
}
const ran = (__BODY__)(host);
let stop = ran;
let receive = null;
if (ran && typeof ran === "object") {
  stop = ran.stop;
  receive = ran.receive;
}
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  receive?.(message);
}
if (typeof stop === "function") {
  stop();
}
"#;

static NEXT_SCENE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq)]
pub struct Scene {
    number: u64,
    is_mounted: Signal<bool>,
    running: CopyValue<Option<(String, Eval)>>,
}

impl Scene {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn has_mounted(&self) -> bool {
        let is_mounted = self.is_mounted;
        is_mounted()
    }

    fn follow(&self, body: Option<String>) -> Option<Eval> {
        let has_mounted = self.has_mounted();
        if !has_mounted {
            return None;
        }
        let last = self.running.peek();
        let last_body = (*last).as_ref().map(|(body, _)| body.clone());
        drop(last);
        let is_same = last_body == body;
        if is_same {
            return None;
        }
        self.close();
        let body = body?;
        let mark = self.number.to_string();
        let script = RUN.replace(MARK_SLOT, &mark);
        let script = script.replace(BODY_SLOT, &body);
        let started = document::eval(&script);
        let mut running = self.running;
        running.set(Some((body, started)));
        Some(started)
    }

    fn close(&self) {
        let mut running = self.running;
        let taken = running.try_write();
        let Ok(mut taken) = taken else {
            return;
        };
        let stopped = taken.take();
        drop(taken);
        let Some((_, script)) = stopped else {
            return;
        };
        let _ = script.send(CLOSE);
    }

    pub fn send(&self, message: &[f64]) {
        let running = self.running.peek();
        let Some((_, script)) = &*running else {
            return;
        };
        let _ = script.send(message);
    }
}

fn next_scene_number() -> u64 {
    NEXT_SCENE.fetch_add(1, Ordering::Relaxed)
}

fn use_started_scene(body: Option<String>) -> (Scene, Option<Eval>) {
    let number = use_hook(next_scene_number);
    let is_mounted = use_signal(|| false);
    let running = use_hook(|| CopyValue::new(None));
    let scene = Scene {
        number,
        is_mounted,
        running,
    };
    use_drop(move || scene.close());
    let started = scene.follow(body);
    (scene, started)
}

pub fn use_scene(body: Option<String>) -> Scene {
    let (scene, _) = use_started_scene(body);
    scene
}

async fn listen<T: DeserializeOwned + 'static>(mut reading: Signal<Option<T>>, mut script: Eval) {
    loop {
        let received = script.recv::<T>().await;
        match received {
            Ok(read) => reading.set(Some(read)),
            Err(EvalError::Serialization(_)) => continue,
            Err(_) => return,
        }
    }
}

pub fn use_scene_reading<T: DeserializeOwned + 'static>(
    body: Option<String>,
) -> (Scene, Signal<Option<T>>) {
    let reading = use_signal(|| None);
    let (scene, started) = use_started_scene(body);
    if let Some(started) = started {
        spawn(listen(reading, started));
    }
    (scene, reading)
}
