use dioxus::document::Eval;
use dioxus::prelude::*;

const FILL_RING: &str = r#"
const [arcId, durationMs, isRunning] = await dioxus.recv();
const fill = document.getElementById(arcId);
const keyframes = [{ strokeDashoffset: 1 }, { strokeDashoffset: 0 }];
const options = { duration: durationMs, easing: "linear", fill: "forwards" };
const animation = fill?.animate?.(keyframes, options);
const follow = (shouldRun) => {
  if (!animation) {
    return;
  }
  const isPaused = animation.playState === "paused";
  const isPlaying = animation.playState === "running";
  if (shouldRun && isPaused) {
    animation.play();
    return;
  }
  if (!shouldRun && isPlaying) {
    animation.pause();
  }
};
if (animation) {
  animation.pause();
  animation.onfinish = () => dioxus.send(true);
}
follow(isRunning);
let message = await dioxus.recv();
while (message !== null) {
  follow(message);
  message = await dioxus.recv();
}
if (animation) {
  animation.onfinish = null;
  animation.cancel();
}
"#;

async fn end_on_finish(mut script: Eval, on_end: Callback<()>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        on_end.call(());
    }
}

fn stop_fill(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(None::<bool>);
}

pub fn use_slide_clock(
    arc_id: String,
    slide_key: &'static str,
    is_rotating: bool,
    is_running: bool,
    duration_ms: f64,
    on_end: Callback<()>,
) {
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let mut latest_running = use_hook(|| CopyValue::new(is_running));
    latest_running.set(is_running);
    let watched = (&slide_key, &is_rotating);
    let start = use_reactive(watched, move |(_, is_rotating)| {
        stop_fill(script);
        if !is_rotating {
            return;
        }
        let running = document::eval(FILL_RING);
        let is_running = latest_running.cloned();
        let _ = running.send((arc_id.clone(), duration_ms, is_running));
        spawn(end_on_finish(running, on_end));
        script.set(Some(running));
    });
    use_effect(start);
    let follow = use_reactive((&is_running,), move |(is_running,)| {
        let current = *script.peek();
        let Some(running) = current else {
            return;
        };
        let _ = running.send(Some(is_running));
    });
    use_effect(follow);
    use_drop(move || stop_fill(script));
}
