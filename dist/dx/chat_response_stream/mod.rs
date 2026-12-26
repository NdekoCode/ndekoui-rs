#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::text_stream::{
    DEFAULT_SPEED, SourcedProgress, StreamProgress, chunk_size_of, delay_of, pieces_of,
    revealed_pieces_of, segments_of,
};
use ndekoui_dioxus::time::Ticker;

pub use ndekoui_dioxus::text_stream::{StreamMode, StreamSegment};

const DEFAULT_FADE_MS: u32 = 150;

const SEGMENT: &str = "transition-opacity ease-(--ease-out-strong) starting:opacity-0";

#[derive(Clone, PartialEq)]
pub enum TextSource {
    Text(String),
    Arriving {
        text: ReadSignal<String>,
        is_done: ReadSignal<bool>,
    },
}

impl Default for TextSource {
    fn default() -> Self {
        Self::Text(String::new())
    }
}

impl From<String> for TextSource {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&str> for TextSource {
    fn from(text: &str) -> Self {
        Self::Text(text.to_string())
    }
}

impl TextSource {
    fn is_text(&self) -> bool {
        matches!(self, Self::Text(_))
    }

    fn whole_text(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Arriving { .. } => String::new(),
        }
    }

    fn arrived_text(&self) -> String {
        match self {
            Self::Text(_) => String::new(),
            Self::Arriving { text, .. } => text.cloned(),
        }
    }

    fn has_arrived(&self) -> bool {
        match self {
            Self::Text(_) => false,
            Self::Arriving { is_done, .. } => is_done(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct TextStreamOptions {
    pub text_stream: TextSource,
    pub speed: u32,
    pub mode: StreamMode,
    pub on_complete: Option<EventHandler<()>>,
    pub segment_delay: Option<u32>,
    pub character_chunk_size: Option<usize>,
}

impl TextStreamOptions {
    pub fn new(text_stream: impl Into<TextSource>) -> Self {
        Self {
            text_stream: text_stream.into(),
            speed: DEFAULT_SPEED,
            mode: StreamMode::default(),
            on_complete: None,
            segment_delay: None,
            character_chunk_size: None,
        }
    }
}

type StreamState = Signal<SourcedProgress<TextSource>>;

#[derive(Clone, PartialEq)]
pub struct TextStream {
    pub displayed_text: String,
    pub segments: Vec<StreamSegment>,
    pub is_complete: bool,
    pub is_paused: bool,
    state: StreamState,
    latest_source: CopyValue<TextSource>,
}

impl TextStream {
    fn change(&self, change: impl FnOnce(StreamProgress) -> StreamProgress) {
        change_progress(self.state, self.latest_source, change);
    }

    pub fn reset(&self) {
        self.change(StreamProgress::reset);
    }

    pub fn start_streaming(&self) {
        self.change(StreamProgress::restarted);
    }

    pub fn pause(&self) {
        self.change(StreamProgress::paused);
    }

    pub fn resume(&self) {
        self.change(StreamProgress::resumed);
    }
}

fn change_progress(
    mut state: StreamState,
    latest_source: CopyValue<TextSource>,
    change: impl FnOnce(StreamProgress) -> StreamProgress,
) {
    let source = latest_source.cloned();
    let mut sourced = state.write();
    sourced.change(&source, change);
}

fn advance(
    mut state: StreamState,
    latest_source: CopyValue<TextSource>,
    piece_count: usize,
) -> bool {
    let source = latest_source.cloned();
    let mut sourced = state.write();
    sourced.change(&source, |progress| progress.advanced(piece_count));
    let progress = sourced.progress_for(&source);
    progress.is_done(piece_count)
}

async fn tick(
    state: StreamState,
    latest_source: CopyValue<TextSource>,
    delay_ms: u32,
    piece_count: usize,
) {
    let delay = u64::from(delay_ms);
    let mut ticker = Ticker::every_ms(delay);
    while ticker.next().await {
        let is_done = advance(state, latest_source, piece_count);
        if is_done {
            break;
        }
    }
}

fn stop(mut ticker: CopyValue<Option<Task>>) {
    let running = ticker.take();
    if let Some(task) = running {
        task.cancel();
    }
}

fn visible_pieces_of(
    source: &TextSource,
    pieces: &[String],
    revealed: usize,
    mode: StreamMode,
    chunk_size: usize,
) -> Vec<String> {
    if source.is_text() {
        return revealed_pieces_of(pieces, revealed);
    }
    let arrived = source.arrived_text();
    pieces_of(&arrived, mode, chunk_size)
}

fn completion_of(source: &TextSource, progress: StreamProgress, piece_count: usize) -> bool {
    if source.is_text() {
        return progress.is_done(piece_count);
    }
    source.has_arrived()
}

pub fn use_text_stream(options: TextStreamOptions) -> TextStream {
    let TextStreamOptions {
        text_stream,
        speed,
        mode,
        on_complete,
        segment_delay,
        character_chunk_size,
    } = options;
    let first_source = text_stream.clone();
    let state = use_signal(move || SourcedProgress::new(first_source));
    let mut latest_source = use_hook(|| CopyValue::new(text_stream.clone()));
    latest_source.set(text_stream.clone());
    let progress = state.read().progress_for(&text_stream);
    let is_whole_text = text_stream.is_text();
    let whole_text = text_stream.whole_text();
    let delay = delay_of(speed, segment_delay);
    let chunk_size = chunk_size_of(speed, character_chunk_size);
    let pieces = pieces_of(&whole_text, mode, chunk_size);
    let piece_count = pieces.len();
    let is_idle = progress.is_idle(piece_count);
    let run = progress.run();
    let revealed = progress.revealed();
    let visible_pieces = visible_pieces_of(&text_stream, &pieces, revealed, mode, chunk_size);
    let displayed_text = visible_pieces.concat();
    let segments = segments_of(&visible_pieces);
    let is_complete = completion_of(&text_stream, progress, piece_count);
    let has_content = !displayed_text.is_empty();
    let should_notify = is_complete && has_content;
    let mut ticker = use_hook(|| CopyValue::new(None::<Task>));

    let timing = (&is_whole_text, &is_idle, &delay, &piece_count, &run);
    let follow = use_reactive(
        timing,
        move |(is_whole_text, is_idle, delay, piece_count, _run)| {
            stop(ticker);
            if !is_whole_text {
                return;
            }
            if is_idle {
                return;
            }
            let task = spawn(tick(state, latest_source, delay, piece_count));
            ticker.set(Some(task));
        },
    );
    use_effect(follow);
    use_drop(move || stop(ticker));

    let notifying = (&should_notify, &run);
    let notify = use_reactive(notifying, move |(should_notify, _run)| {
        if !should_notify {
            return;
        }
        if let Some(on_complete) = on_complete {
            on_complete.call(());
        }
    });
    use_effect(notify);

    TextStream {
        displayed_text,
        segments,
        is_complete,
        is_paused: progress.is_paused(),
        state,
        latest_source,
    }
}

#[component]
pub fn ResponseStreamSegments(
    segments: Vec<StreamSegment>,
    fade_duration: Option<u32>,
    #[props(into)] class: Option<String>,
) -> Element {
    let duration = fade_duration.unwrap_or(DEFAULT_FADE_MS);
    let fade_style = format!("transition-duration:{duration}ms");
    let caller_class = class.unwrap_or_default();
    let class = cn(&["whitespace-pre-wrap", &caller_class]);

    rsx! {
        span { class,
            for segment in segments {
                span {
                    key: "{segment.index}",
                    style: "{fade_style}",
                    class: SEGMENT,
                    "{segment.text}"
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResponseStreamAs {
    #[default]
    Div,
    P,
    Span,
}

#[component]
pub fn ResponseStream(
    #[props(into)] text_stream: TextSource,
    #[props(default)] r#as: ResponseStreamAs,
    #[props(into)] class: Option<String>,
    fade_duration: Option<u32>,
    #[props(default)] mode: StreamMode,
    #[props(default = DEFAULT_SPEED)] speed: u32,
    on_complete: Option<EventHandler<()>>,
    segment_delay: Option<u32>,
    character_chunk_size: Option<usize>,
) -> Element {
    let options = TextStreamOptions {
        text_stream,
        speed,
        mode,
        on_complete,
        segment_delay,
        character_chunk_size,
    };
    let stream = use_text_stream(options);
    let caller_class = class.unwrap_or_default();
    let class = cn(&["whitespace-pre-wrap", &caller_class]);
    let is_fade = mode == StreamMode::Fade;
    let content = rsx! {
        if is_fade {
            ResponseStreamSegments { segments: stream.segments, fade_duration }
        } else {
            "{stream.displayed_text}"
        }
    };

    match r#as {
        ResponseStreamAs::Div => rsx! {
            div { "data-slot": "response-stream", class, {content} }
        },
        ResponseStreamAs::P => rsx! {
            p { "data-slot": "response-stream", class, {content} }
        },
        ResponseStreamAs::Span => rsx! {
            span { "data-slot": "response-stream", class, {content} }
        },
    }
}
