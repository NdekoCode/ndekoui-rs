use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const COUNT_MS: f64 = 1000.0;

fn ease_out(progress: f64) -> f64 {
    let rest = 1.0 - progress;
    let cube = rest * rest * rest;
    1.0 - cube
}

/// The figure as `Intl.NumberFormat('en-US', format)` writes it, then the suffix.
fn written_of(value: f64, format: &NumberFormatOptions, suffix: &str) -> String {
    let formatter = NumberFormat::new(NumberLocale::EnUs, format);
    let Ok(formatter) = formatter else {
        return format!("{value}{suffix}");
    };
    let written = formatter.format(value);
    format!("{written}{suffix}")
}

fn text_of(is_final: bool, final_text: String, rest_text: String) -> String {
    if is_final {
        return final_text;
    }
    rest_text
}

/// Counts from zero to `value` on the page's frames, writing each step, then marks the figure as
/// counted.
async fn count(
    value: f64,
    format: NumberFormatOptions,
    suffix: String,
    mut live: Signal<Option<String>>,
    mut has_counted: Signal<bool>,
) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let ratio = elapsed / COUNT_MS;
        let progress = ratio.clamp(0.0, 1.0);
        let current = value * ease_out(progress);
        let text = written_of(current, &format, &suffix);
        live.set(Some(text));
        if progress >= 1.0 {
            break;
        }
    }
    live.set(None);
    has_counted.set(true);
}

/// A figure that counts up once. The final text is laid out invisibly so the figure never changes
/// width while it counts.
#[component]
pub fn CountUp(
    value: f64,
    format: NumberFormatOptions,
    #[props(into, default)] suffix: String,
    /// False until the figure is loaded: it reads zero, then counts up to its value once.
    is_loaded: bool,
    #[props(into)] class: String,
) -> Element {
    let has_counted = use_signal(|| false);
    let live = use_signal(|| None::<String>);
    let mut running = use_signal(|| None::<Task>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let final_text = written_of(value, &format, &suffix);
    let rest_text = written_of(0.0, &format, &suffix);
    let is_reduced_and_loaded = is_loaded && reduces_motion;
    let is_final = has_counted() || is_reduced_and_loaded;
    let settled_text = text_of(is_final, final_text.clone(), rest_text);
    let counting_text = live();
    let shown_text = counting_text.unwrap_or(settled_text);
    // Effects run once the page has the render, and never on the server. A change stops the
    // count under way, as React's cleanup does, and the task stops with the figure.
    use_effect(use_reactive(
        (&is_loaded, &reduces_motion, &value, &format, &suffix),
        move |(is_loaded, reduces_motion, value, format, suffix)| {
            let earlier = running.take();
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            let was_counted = *has_counted.peek();
            let has_to_count = is_loaded && !was_counted;
            let is_counting = has_to_count && !reduces_motion;
            if !is_counting {
                return;
            }
            let task = spawn(count(value, format, suffix, live, has_counted));
            running.set(Some(task));
        },
    ));
    let classes = cn(&["inline-grid tabular-nums", &class]);
    rsx! {
        span { class: classes,
            span { class: "sr-only", "{final_text}" }
            span {
                "aria-hidden": "true",
                class: "invisible col-start-1 row-start-1",
                "{final_text}"
            }
            span { "aria-hidden": "true", class: "col-start-1 row-start-1", "{shown_text}" }
        }
    }
}
