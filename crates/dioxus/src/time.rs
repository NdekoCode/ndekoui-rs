use dioxus::document::Eval;
use dioxus::prelude::*;

const WAIT: &str = r#"
const delay = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, delay));
"#;

pub fn now_ms() -> f64 {
    clock_now_ms()
}

#[cfg(target_arch = "wasm32")]
fn clock_now_ms() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
fn clock_now_ms() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};

    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH);
    let elapsed = since_epoch.unwrap_or_default();
    let milliseconds = elapsed.as_secs_f64() * 1000.0;
    milliseconds.floor()
}

pub fn local_offset_ms(at_ms: f64) -> f64 {
    clock_offset_ms(at_ms)
}

#[cfg(target_arch = "wasm32")]
fn clock_offset_ms(at_ms: f64) -> f64 {
    let moment = js_sys::Date::new(&at_ms.into());
    let minutes_behind = moment.get_timezone_offset();
    -minutes_behind * 60_000.0
}

#[cfg(not(target_arch = "wasm32"))]
fn clock_offset_ms(at_ms: f64) -> f64 {
    use chrono::{Local, Offset, TimeZone};

    let whole_ms = at_ms.floor() as i64;
    let Some(moment) = Local.timestamp_millis_opt(whole_ms).single() else {
        return 0.0;
    };
    let offset = moment.offset().fix();
    let seconds_ahead = offset.local_minus_utc();
    f64::from(seconds_ahead) * 1000.0
}

pub async fn wait_ms(delay_ms: u64) {
    let timer = document::eval(WAIT);
    let _ = timer.send(delay_ms);
    let _ = timer.await;
}

const TICK: &str = r#"
const delay = await dioxus.recv();
const timer = setInterval(() => {
  dioxus.send(true);
}, delay);
await dioxus.recv();
clearInterval(timer);
"#;

pub struct Ticker {
    timer: Eval,
}

impl Ticker {
    pub fn every_ms(delay_ms: u64) -> Self {
        let timer = document::eval(TICK);
        let _ = timer.send(delay_ms);
        Self { timer }
    }

    pub async fn next(&mut self) -> bool {
        let received = self.timer.recv::<bool>().await;
        received.is_ok()
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        let _ = self.timer.send(false);
    }
}

const FRAMES: &str = r#"
const startedAt = performance.now();
let frame = 0;
function draw(now) {
  dioxus.send(now - startedAt);
  frame = requestAnimationFrame(draw);
}
frame = requestAnimationFrame(draw);
await dioxus.recv();
cancelAnimationFrame(frame);
"#;

pub struct Frames {
    frames: Eval,
}

impl Frames {
    pub fn start() -> Self {
        let frames = document::eval(FRAMES);
        Self { frames }
    }

    pub async fn next(&mut self) -> Option<f64> {
        let received = self.frames.recv::<f64>().await;
        received.ok()
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        let _ = self.frames.send(false);
    }
}
