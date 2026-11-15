//! The demo of chat-response-stream, as `app/kit/_demos/chat-live.tsx`
//! draws it in ndekoui.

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

/// An invisible copy of the whole reply holds its final height, so the pane
/// never grows while it streams.
const RESERVED_STREAM_TEXT: &str =
    "text-foreground min-h-16 text-sm leading-relaxed col-start-1 row-start-1 invisible";

/// The mode as ndekoui names it.
fn mode_name_of(mode: StreamMode) -> &'static str {
    match mode {
        StreamMode::Typewriter => "typewriter",
        StreamMode::Fade => "fade",
    }
}

/// One mode: the whole reply until the first run, then the reply streamed
/// from the start on each run.
#[component]
fn StreamPane(mode: StreamMode, #[prop(into)] run_count: Signal<u32>) -> impl IntoView {
    let has_streamed = move || run_count.get() > 0;
    // Reading the run mounts a new stream on each run.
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

/// Both modes side by side, streamed again from the start by the button.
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

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <ResponseStreamDemo /> }.into_any()
}
