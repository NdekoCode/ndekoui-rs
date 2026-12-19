use dioxus::document::Eval;
use dioxus::prelude::*;

/// Plays the fill of the bar inside the tab whose id it receives, held at first, and sends `true`
/// when the fill ends. After that it receives whether the clock runs, until it receives `null`.
/// It runs in the page, since Dioxus desktop and mobile run Rust outside the webview.
const FILL_BAR: &str = r#"
const [tabId, durationMs, isRunning] = await dioxus.recv();
const fill = document.getElementById(tabId)?.querySelector(":scope > span > span");
const keyframes = [{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }];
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

/// Moves the carousel on each time the fill the script plays ends.
async fn end_on_finish(mut script: Eval, on_end: Callback<()>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        on_end.call(());
    }
}

/// Tells the script to stop the fill it plays.
fn stop_fill(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(None::<bool>);
}

/// The time a slide has left is the fill of its bar: a Web Animation on the compositor, so a slide
/// that waits costs no script at all, and a held one costs nothing. Its end moves the carousel on.
/// A new `tab_id` starts a new fill; while `is_running` is false the fill stops where it is and
/// goes on from there.
pub fn use_slide_clock(
    tab_id: String,
    is_rotating: bool,
    is_running: bool,
    duration_ms: f64,
    on_end: Callback<()>,
) {
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let mut latest_running = use_hook(|| CopyValue::new(is_running));
    latest_running.set(is_running);
    // Effects run once the page has the render, and never on the server.
    let start = use_reactive((&tab_id, &is_rotating), move |(tab_id, is_rotating)| {
        stop_fill(script);
        if !is_rotating {
            return;
        }
        let running = document::eval(FILL_BAR);
        let is_running = latest_running.cloned();
        let _ = running.send((tab_id, duration_ms, is_running));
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
