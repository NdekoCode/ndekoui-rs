//! The page's clock.

/// The time in milliseconds since the epoch, as `Date.now()` reads it. Off
/// the page, as on the server, it reads the system's clock.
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

/// Waits `delay_ms` milliseconds on the page's timer, as a promise that
/// `setTimeout` resolves. Call it on the page only, from an event.
pub async fn wait_ms(delay_ms: u64) {
    let delay = i32::try_from(delay_ms).unwrap_or(i32::MAX);
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let window = leptos::prelude::window();
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, delay);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}
