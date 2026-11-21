// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A reply revealed word by word or character by character, from a whole
//! text or from a text still arriving.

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

/// How long a word takes to fade in when nothing else is said.
const DEFAULT_FADE_MS: u32 = 150;

const SEGMENT: &str = "transition-opacity ease-(--ease-out-strong) starting:opacity-0";

/// Where the text of a reply comes from.
#[derive(Clone, PartialEq)]
pub enum TextSource {
    /// A whole text, revealed a piece at a time.
    Text(String),
    /// A reply still arriving, such as one read from the network. What has
    /// arrived shows at once. The caller reads the stream into `text` and
    /// handles its errors.
    Arriving {
        /// What has arrived so far.
        text: ReadSignal<String>,
        /// Whether the last chunk has arrived.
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

    /// The whole text, or nothing for a text still arriving.
    fn whole_text(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Arriving { .. } => String::new(),
        }
    }

    /// What has arrived of a text still arriving, or nothing for a whole
    /// text.
    fn arrived_text(&self) -> String {
        match self {
            Self::Text(_) => String::new(),
            Self::Arriving { text, .. } => text.cloned(),
        }
    }

    /// Whether the last chunk of a text still arriving has arrived.
    fn has_arrived(&self) -> bool {
        match self {
            Self::Text(_) => false,
            Self::Arriving { is_done, .. } => is_done(),
        }
    }
}

/// What `use_text_stream` reads: the source, and how fast and in which
/// pieces it reveals.
#[derive(Clone, PartialEq)]
pub struct TextStreamOptions {
    /// Where the text comes from.
    pub text_stream: TextSource,
    /// From 1, slowest, to 100, fastest.
    pub speed: u32,
    /// Words that fade in, or characters as typed.
    pub mode: StreamMode,
    /// Called once the whole text shows.
    pub on_complete: Option<EventHandler<()>>,
    /// Milliseconds between two revealed pieces; overrides `speed`.
    pub segment_delay: Option<u32>,
    /// Characters revealed at a time in typewriter mode; overrides `speed`.
    pub character_chunk_size: Option<usize>,
}

impl TextStreamOptions {
    /// The options of `text_stream`, every other one at its default.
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

/// The progress of a stream with its source.
type StreamState = Signal<SourcedProgress<TextSource>>;

/// What `use_text_stream` gives: the text revealed so far, its pieces, and
/// the controls of the stream.
#[derive(Clone, PartialEq)]
pub struct TextStream {
    /// The text revealed so far.
    pub displayed_text: String,
    /// The pieces revealed so far, numbered.
    pub segments: Vec<StreamSegment>,
    /// Whether the whole text shows.
    pub is_complete: bool,
    /// Whether the stream waits for `resume`.
    pub is_paused: bool,
    state: StreamState,
    latest_source: CopyValue<TextSource>,
}

impl TextStream {
    fn change(&self, change: impl FnOnce(StreamProgress) -> StreamProgress) {
        change_progress(self.state, self.latest_source, change);
    }

    /// Back to no piece revealed, in the same run. A text still arriving
    /// keeps what arrived: its caller owns it.
    pub fn reset(&self) {
        self.change(StreamProgress::reset);
    }

    /// Back to no piece revealed, with the timer started over.
    pub fn start_streaming(&self) {
        self.change(StreamProgress::restarted);
    }

    /// Holds the stream where it is.
    pub fn pause(&self) {
        self.change(StreamProgress::paused);
    }

    /// Runs the stream on from where it paused.
    pub fn resume(&self) {
        self.change(StreamProgress::resumed);
    }
}

/// Applies `change` to the progress of the latest source.
fn change_progress(
    mut state: StreamState,
    latest_source: CopyValue<TextSource>,
    change: impl FnOnce(StreamProgress) -> StreamProgress,
) {
    let source = latest_source.cloned();
    let mut sourced = state.write();
    sourced.change(&source, change);
}

/// Reveals one more piece, and says whether every piece shows.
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

/// Reveals a piece every `delay_ms` until every piece shows or the task is
/// cancelled.
async fn tick(
    state: StreamState,
    latest_source: CopyValue<TextSource>,
    delay_ms: u32,
    piece_count: usize,
) {
    let delay = u64::from(delay_ms);
    // One steady interval, as React's `setInterval`: waits chained one
    // after the other would drift a little at each piece.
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

/// The pieces that show: the revealed pieces of a whole text, or every
/// piece of what has arrived.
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

/// Whether the whole text shows: every piece of a whole text revealed, or
/// the last chunk of a text still arriving arrived.
fn completion_of(source: &TextSource, progress: StreamProgress, piece_count: usize) -> bool {
    if source.is_text() {
        return progress.is_done(piece_count);
    }
    source.has_arrived()
}

/// Reveals a text a piece at a time: words in fade mode, a few characters
/// in typewriter mode. A text still arriving shows as it arrives. A new
/// source starts over.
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
    // The timer reads the source of the latest render, as the page shows it.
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

    // Effects run once the page has the render, and never on the server.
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

/// The words of a reply as they arrive, each fading in.
#[component]
pub fn ResponseStreamSegments(
    segments: Vec<StreamSegment>,
    /// How long each word takes to fade in, in milliseconds.
    fade_duration: Option<u32>,
    #[props(into)] class: Option<String>,
) -> Element {
    let duration = fade_duration.unwrap_or(DEFAULT_FADE_MS);
    let fade_style = format!("transition-duration:{duration}ms");
    let caller_class = class.unwrap_or_default();
    let class = cn(&["whitespace-pre-wrap", &caller_class]);

    // A segment keeps its element when its text grows, as a word of a text
    // still arriving does.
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

/// The element `ResponseStream` draws, as its `as` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResponseStreamAs {
    #[default]
    Div,
    P,
    Span,
}

/// A reply revealed as it streams: words that fade in, or characters as
/// typed.
#[component]
pub fn ResponseStream(
    /// Where the text comes from.
    #[props(into)]
    text_stream: TextSource,
    /// The element drawn around the text.
    #[props(default)]
    r#as: ResponseStreamAs,
    #[props(into)] class: Option<String>,
    /// Fade mode only: how long each word takes to appear, in milliseconds.
    fade_duration: Option<u32>,
    /// Words that fade in, or characters as typed, the default.
    #[props(default)]
    mode: StreamMode,
    /// From 1, slowest, to 100, fastest.
    #[props(default = DEFAULT_SPEED)]
    speed: u32,
    /// Called once the whole text shows.
    on_complete: Option<EventHandler<()>>,
    /// Milliseconds between two revealed pieces; overrides `speed`.
    segment_delay: Option<u32>,
    /// Characters revealed at a time in typewriter mode; overrides `speed`.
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
