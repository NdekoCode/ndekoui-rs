use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

const COUNT_MS: f64 = 1000.0;

fn ease_out(progress: f64) -> f64 {
    let rest = 1.0 - progress;
    let cube = rest * rest * rest;
    1.0 - cube
}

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

async fn count(
    value: f64,
    format: NumberFormatOptions,
    suffix: String,
    live: Signal<Option<String>>,
    has_counted: Signal<bool>,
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

pub struct CountUp {
    key: Key,
    value: f64,
    format: NumberFormatOptions,
    suffix: String,
    is_loaded: bool,
    look: Look,
}

component!(CountUp);

#[allow(dead_code)]
impl CountUp {
    #[track_caller]
    pub fn new(format: NumberFormatOptions) -> Self {
        Self {
            key: Key::here(),
            value: 0.0,
            format,
            suffix: String::new(),
            is_loaded: false,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    pub fn is_loaded(mut self, is_loaded: bool) -> Self {
        self.is_loaded = is_loaded;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CountUp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            format,
            suffix,
            is_loaded,
            look,
            ..
        } = self;

        let has_counted = use_signal(window, cx, || false);
        let live = use_signal(window, cx, || None::<String>);
        let running = use_signal(window, cx, || None::<Task>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let final_text = written_of(value, &format, &suffix);
        let rest_text = written_of(0.0, &format, &suffix);
        let is_reduced_and_loaded = is_loaded && reduces_motion;
        let is_final = has_counted() || is_reduced_and_loaded;
        let settled_text = text_of(is_final, final_text.clone(), rest_text);
        let counting_text = live();
        let shown_text = counting_text.unwrap_or(settled_text);
        use_reactive_effect(
            window,
            cx,
            (is_loaded, reduces_motion, value, format, suffix.clone()),
            move |(is_loaded, reduces_motion, value, format, suffix)| {
                let earlier = std::mem::take(&mut *running.write());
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
        );
        let looks = cn([Look::new().grid().tabular(), look]);
        div()
            .look(looks)
            .child(div().look(Look::new().sr_only()).child(final_text.clone()))
            .child(
                div()
                    .look(Look::new().invisible().col_start(1).row_start(1))
                    .data("aria-hidden", true)
                    .child(final_text),
            )
            .child(
                div()
                    .look(Look::new().col_start(1).row_start(1))
                    .data("aria-hidden", true)
                    .child(shown_text),
            )
    }
}
