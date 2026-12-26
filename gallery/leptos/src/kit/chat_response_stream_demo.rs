use leptos::prelude::*;
use ndekoui_leptos::icons::RefreshCwIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_response_stream::{
    ResponseStream, ResponseStreamAs, StreamMode, TextSource,
};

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
fn StreamPane(mode: StreamMode, #[prop(into)] run_count: Signal<u32>) -> impl IntoView {
    let has_streamed = move || run_count.get() > 0;
    let stream = move || {
        run_count.track();
        view! {
            <ResponseStream
                r#as=ResponseStreamAs::P
                mode=mode
                text_stream=TextSource::from(STREAMED_REPLY)
                class=STACKED_STREAM_TEXT
            />
        }
    };
    let whole_reply = || view! { <p class=STACKED_STREAM_TEXT>{STREAMED_REPLY}</p> };

    view! {
        <div class="flex flex-col gap-2">
            <p class="text-muted-foreground font-mono text-[11px]">
                "mode='" {mode_name_of(mode)} "'"
            </p>
            <div class="grid">
                <p aria-hidden="true" class=RESERVED_STREAM_TEXT>
                    {STREAMED_REPLY}
                </p>
                <Show when=has_streamed fallback=whole_reply>
                    {stream}
                </Show>
            </div>
        </div>
    }
}

#[component]
pub fn ResponseStreamDemo() -> impl IntoView {
    let run_count = RwSignal::new(0_u32);
    let stream_again = move |_| run_count.update(|count| *count += 1);
    let modes = STREAM_MODES.iter();
    let panes = modes.map(|mode| view! { <StreamPane mode=*mode run_count=run_count /> });
    let panes = panes.collect_view();

    view! {
        <div class="flex w-full flex-col items-start gap-4">
            <div class="grid w-full gap-6 sm:grid-cols-2">{panes}</div>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=stream_again>
                <RefreshCwIcon />
                "Stream the reply"
            </Button>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <ResponseStreamDemo /> }.into_any()
}
