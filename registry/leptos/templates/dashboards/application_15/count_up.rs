use leptos::html::Span;
use leptos::prelude::*;
use leptos::web_sys::HtmlSpanElement;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const COUNT_MS: f64 = 1000.0;

fn ease_out(progress: f64) -> f64 {
    let rest = 1.0 - progress;
    let cubed = rest * rest * rest;
    1.0 - cubed
}

fn text_of(options: &NumberFormatOptions, value: f64, suffix: &str) -> String {
    let formatter = NumberFormat::new(NumberLocale::EnUs, options);
    let Ok(formatter) = formatter else {
        return format!("{value}{suffix}");
    };
    let written = formatter.format(value);
    format!("{written}{suffix}")
}

fn shown_text_of(is_final: bool, final_text: &str, rest_text: &str) -> String {
    if is_final {
        return final_text.to_string();
    }
    rest_text.to_string()
}

/// One count, frame by frame.
#[derive(Clone, Copy)]
struct Count {
    options: NumberFormatOptions,
    value: f64,
    suffix: &'static str,
    run: u64,
    runs: StoredValue<u64>,
    has_counted: RwSignal<bool>,
}

/// Writes one frame of the count to the element, then asks for the next one, until the count is
/// done or a newer run took over.
fn count_frame(element: HtmlSpanElement, count: Count, started_at: Option<f64>) {
    request_animation_frame(move || {
        let current_run = count.runs.try_get_value();
        let is_current = current_run == Some(count.run);
        if !is_current {
            return;
        }
        let now = now_ms();
        let begun = started_at.unwrap_or(now);
        let elapsed = now - begun;
        let ratio = elapsed / COUNT_MS;
        let progress = ratio.min(1.0);
        let eased = ease_out(progress);
        let current = count.value * eased;
        let text = text_of(&count.options, current, count.suffix);
        element.set_text_content(Some(&text));
        if progress < 1.0 {
            count_frame(element, count, Some(begun));
            return;
        }
        let _ = count.has_counted.try_set(true);
    });
}

/// A figure that counts up once. The text is written to the element on each frame, so nothing
/// renders while it counts, and the final text is laid out invisibly so the figure never changes
/// width.
#[component]
pub fn CountUp(
    value: f64,
    format: NumberFormatOptions,
    suffix: &'static str,
    /// False until the figure is loaded: it reads zero, then counts up to its value once.
    #[prop(into)]
    is_loaded: Signal<bool>,
    class: &'static str,
) -> impl IntoView {
    let live_ref = NodeRef::<Span>::new();
    let has_counted = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let runs = StoredValue::new(0_u64);
    let final_text = text_of(&format, value, suffix);
    let rest_text = text_of(&format, 0.0, suffix);
    let shown_final = final_text.clone();
    let shown_text = move || {
        let loaded = is_loaded.get();
        let reduces = should_reduce_motion.get();
        let is_reduced_and_loaded = loaded && reduces;
        let counted = has_counted.get();
        let is_final = counted || is_reduced_and_loaded;
        shown_text_of(is_final, &shown_final, &rest_text)
    };
    // Effects run after mount, and never on the server. A new run stops the last one, as
    // React's cleanup cancels its frame.
    Effect::new(move |_| {
        let loaded = is_loaded.get();
        let counted = has_counted.get();
        let reduces = should_reduce_motion.get();
        runs.update_value(|count| *count += 1);
        let has_to_count = loaded && !counted;
        let is_counting = has_to_count && !reduces;
        if !is_counting {
            return;
        }
        let Some(element) = live_ref.get_untracked() else {
            return;
        };
        let count = Count {
            options: format,
            value,
            suffix,
            run: runs.get_value(),
            runs,
            has_counted,
        };
        count_frame(element, count, None);
    });
    let classes = cn(&["inline-grid tabular-nums", class]);
    let hidden_text = final_text.clone();
    view! {
        <span class=classes>
            <span class="sr-only">{final_text}</span>
            <span aria-hidden="true" class="invisible col-start-1 row-start-1">
                {hidden_text}
            </span>
            <span node_ref=live_ref aria-hidden="true" class="col-start-1 row-start-1">
                {shown_text}
            </span>
        </span>
    }
}
