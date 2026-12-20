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
    let delay = i32::try_from(delay_ms).unwrap_or(i32::MAX);
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let window = leptos::prelude::window();
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, delay);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}
