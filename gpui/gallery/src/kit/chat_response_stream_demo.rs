use ndekoui_gpui::icons::RefreshCwIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_response_stream::{ResponseStream, ResponseStreamAs, StreamMode};

const STREAMED_REPLY: &str = "The 2.4 release moves pagination to cursors, raises the rate limit for workspace tokens and adds an endpoint to delete comments.";

const STREAM_MODES: [StreamMode; 2] = [StreamMode::Typewriter, StreamMode::Fade];

fn stacked_stream_text_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .min_h_16()
        .text_sm()
        .line_height(relative(1.625))
        .col_start(1)
        .row_start(1)
}

fn reserved_stream_text_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .min_h_16()
        .text_sm()
        .line_height(relative(1.625))
        .col_start(1)
        .row_start(1)
        .invisible()
}

fn mode_name_of(mode: StreamMode) -> &'static str {
    match mode {
        StreamMode::Typewriter => "typewriter",
        StreamMode::Fade => "fade",
    }
}

struct StreamPane {
    key: Key,
    mode: StreamMode,
    run_count: u32,
}

component!(StreamPane);

impl StreamPane {
    #[track_caller]
    pub fn new(mode: StreamMode) -> Self {
        Self {
            key: Key::here(),
            mode,
            run_count: 0,
        }
    }

    pub fn run_count(mut self, run_count: u32) -> Self {
        self.run_count = run_count;
        self
    }
}

impl RenderOnce for StreamPane {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mode, run_count, ..
        } = self;

        let has_streamed = run_count > 0;
        let mode_name = mode_name_of(mode);
        let runs = has_streamed.then_some(run_count);

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .font_family(MONO)
                            .text_size(px(11.0)),
                    )
                    .child(format!("mode='{mode_name}'")),
            )
            .child(
                div()
                    .look(Look::new().grid())
                    .child(
                        div()
                            .look(reserved_stream_text_look())
                            .child(STREAMED_REPLY),
                    )
                    .when(!has_streamed, |parent| {
                        parent.child(div().look(stacked_stream_text_look()).child(STREAMED_REPLY))
                    })
                    .children(runs.into_iter().map(|run| {
                        ResponseStream::new()
                            .key(run.to_string())
                            .look(stacked_stream_text_look())
                            .r#as(ResponseStreamAs::P)
                            .mode(mode)
                            .text_stream(STREAMED_REPLY)
                    })),
            )
    }
}

pub struct ResponseStreamDemo {
    key: Key,
}

component!(ResponseStreamDemo);
ndekoui_gpui::default_new!(ResponseStreamDemo);

#[allow(dead_code)]
impl ResponseStreamDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ResponseStreamDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let run_count = use_signal(window, cx, || 0_u32);
        let count = run_count();

        div()
            .look(Look::new().flex().w_full().flex_col().items_start().gap_4())
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .w_full()
                            .gap_6()
                            .sm(|look| look.grid_cols(2)),
                    )
                    .children(STREAM_MODES.into_iter().map(|mode| {
                        StreamPane::new(mode)
                            .key(format!("{mode:?}"))
                            .run_count(count)
                    })),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| *run_count.write() += 1)
                    .child(RefreshCwIcon::new())
                    .child("Stream the reply"),
            )
    }
}
