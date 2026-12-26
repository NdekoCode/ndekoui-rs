use dioxus::prelude::*;
use ndekoui_dioxus::icons::RefreshCwIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_response_stream::{ResponseStream, ResponseStreamAs, StreamMode};

const STREAMED_REPLY: &str = "The 2.4 release moves pagination to cursors, raises the rate limit for workspace tokens and adds an endpoint to delete comments.";

const STREAM_MODES: [StreamMode; 2] = [StreamMode::Typewriter, StreamMode::Fade];

const STACKED_STREAM_TEXT: &str =
    "text-foreground min-h-16 text-sm leading-relaxed col-start-1 row-start-1";

const RESERVED_STREAM_TEXT: &str =
    "text-foreground min-h-16 text-sm leading-relaxed col-start-1 row-start-1 invisible";

fn mode_name_of(mode: StreamMode) -> &'static str {
    match mode {
        StreamMode::Typewriter => "typewriter",
        StreamMode::Fade => "fade",
    }
}

#[component]
fn StreamPane(mode: StreamMode, run_count: u32) -> Element {
    let has_streamed = run_count > 0;
    let mode_name = mode_name_of(mode);
    let runs = has_streamed.then_some(run_count);

    rsx! {
        div { class: "flex flex-col gap-2",
            p { class: "text-muted-foreground font-mono text-[11px]", "mode='{mode_name}'" }
            div { class: "grid",
                p { aria_hidden: "true", class: RESERVED_STREAM_TEXT, "{STREAMED_REPLY}" }
                if !has_streamed {
                    p { class: STACKED_STREAM_TEXT, "{STREAMED_REPLY}" }
                }
                for run in runs {
                    ResponseStream {
                        key: "{run}",
                        r#as: ResponseStreamAs::P,
                        mode,
                        text_stream: STREAMED_REPLY,
                        class: STACKED_STREAM_TEXT,
                    }
                }
            }
        }
    }
}

#[component]
pub fn ResponseStreamDemo() -> Element {
    let mut run_count = use_signal(|| 0_u32);
    let count = run_count();

    rsx! {
        div { class: "flex w-full flex-col items-start gap-4",
            div { class: "grid w-full gap-6 sm:grid-cols-2",
                for mode in STREAM_MODES {
                    StreamPane { key: "{mode:?}", mode, run_count: count }
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| run_count += 1,
                RefreshCwIcon {}
                "Stream the reply"
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        ResponseStreamDemo {}
    }
}
