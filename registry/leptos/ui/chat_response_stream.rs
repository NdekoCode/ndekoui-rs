// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A reply revealed word by word or character by character, from a whole
//! text or from a text still arriving.

#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::time::Duration;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::text_stream::{
    DEFAULT_SPEED, SourcedProgress, StreamProgress, chunk_size_of, delay_of, pieces_of,
    revealed_pieces_of, segments_of,
};

pub use ndekoui_leptos::text_stream::{StreamMode, StreamSegment};

/// How long a word takes to fade in when nothing else is said.
const DEFAULT_FADE_MS: u32 = 150;

const SEGMENT: &str = "transition-opacity ease-(--ease-out-strong) starting:opacity-0";

/// Where the text of a reply comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum TextSource {
    /// A whole text, revealed a piece at a time.
    Text(String),
    /// A reply still arriving, such as one read from the network. What has
    /// arrived shows at once. The caller reads the stream into `text` and
    /// handles its errors.
    Arriving {
        /// What has arrived so far.
        text: Signal<String>,
        /// Whether the last chunk has arrived.
        is_done: Signal<bool>,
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
            Self::Arriving { text, .. } => text.get(),
        }
    }

    /// Whether the last chunk of a text still arriving has arrived.
    fn has_arrived(&self) -> bool {
        match self {
            Self::Text(_) => false,
            Self::Arriving { is_done, .. } => is_done.get(),
        }
    }
}

/// What `use_text_stream` reads: the source, and how fast and in which
/// pieces it reveals.
#[derive(Clone, Copy)]
pub struct TextStreamOptions {
    /// Where the text comes from.
    pub text_stream: Signal<TextSource>,
    /// From 1, slowest, to 100, fastest.
    pub speed: Signal<u32>,
    /// Words that fade in, or characters as typed.
    pub mode: Signal<StreamMode>,
    /// Called once the whole text shows.
    pub on_complete: Option<Callback<()>>,
    /// Milliseconds between two revealed pieces; overrides `speed`.
    pub segment_delay: Signal<Option<u32>>,
    /// Characters revealed at a time in typewriter mode; overrides `speed`.
    pub character_chunk_size: Signal<Option<usize>>,
}

impl TextStreamOptions {
    /// The options of `text_stream`, every other one at its default.
    pub fn new(text_stream: impl Into<Signal<TextSource>>) -> Self {
        Self {
            text_stream: text_stream.into(),
            speed: Signal::stored(DEFAULT_SPEED),
            mode: Signal::stored(StreamMode::default()),
            on_complete: None,
            segment_delay: Signal::stored(None),
            character_chunk_size: Signal::stored(None),
        }
    }
}

/// What `use_text_stream` gives: the text revealed so far, its pieces, and
/// the controls of the stream.
#[derive(Clone, Copy)]
pub struct TextStream {
    /// The text revealed so far.
    pub displayed_text: Signal<String>,
    /// The pieces revealed so far, numbered.
    pub segments: Signal<Vec<StreamSegment>>,
    /// Whether the whole text shows.
    pub is_complete: Signal<bool>,
    /// Whether the stream waits for `resume`.
    pub is_paused: Signal<bool>,
    source: Signal<TextSource>,
    state: RwSignal<SourcedProgress<TextSource>>,
}

impl TextStream {
    fn change(&self, change: impl FnOnce(StreamProgress) -> StreamProgress) {
        let source = self.source.get_untracked();
        self.state.update(|state| state.change(&source, change));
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
    let first_source = text_stream.get_untracked();
    let state = RwSignal::new(SourcedProgress::new(first_source));
    let progress = Memo::new(move |_| {
        let source = text_stream.get();
        state.with(|state| state.progress_for(&source))
    });
    let is_whole_text = Memo::new(move |_| text_stream.with(TextSource::is_text));
    let whole_text = Memo::new(move |_| text_stream.with(TextSource::whole_text));
    let delay = Memo::new(move |_| delay_of(speed.get(), segment_delay.get()));
    let chunk_size = Memo::new(move |_| chunk_size_of(speed.get(), character_chunk_size.get()));
    let pieces = Memo::new(move |_| {
        let current_mode = mode.get();
        let size = chunk_size.get();
        whole_text.with(|text| pieces_of(text, current_mode, size))
    });
    let piece_count = Memo::new(move |_| pieces.with(Vec::len));
    let is_idle = Memo::new(move |_| progress.get().is_idle(piece_count.get()));
    let is_paused = Memo::new(move |_| progress.get().is_paused());
    let run = Memo::new(move |_| progress.get().run());
    let visible_pieces = Memo::new(move |_| {
        let revealed = progress.get().revealed();
        let current_mode = mode.get();
        let size = chunk_size.get();
        let source = text_stream.get();
        pieces.with(|pieces| visible_pieces_of(&source, pieces, revealed, current_mode, size))
    });
    let displayed_text = Memo::new(move |_| visible_pieces.with(|pieces| pieces.concat()));
    let segments = Memo::new(move |_| visible_pieces.with(|pieces| segments_of(pieces)));
    let is_complete = Memo::new(move |_| {
        let current = progress.get();
        let count = piece_count.get();
        text_stream.with(|source| completion_of(source, current, count))
    });
    let should_notify = Memo::new(move |_| {
        let has_content = displayed_text.with(|text| !text.is_empty());
        is_complete.get() && has_content
    });
    let stream = TextStream {
        displayed_text: displayed_text.into(),
        segments: segments.into(),
        is_complete: is_complete.into(),
        is_paused: is_paused.into(),
        source: text_stream,
        state,
    };

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        // Each run starts the timer over.
        run.track();
        if !is_whole_text.get() {
            return;
        }
        if is_idle.get() {
            return;
        }
        let count = piece_count.get();
        let milliseconds = u64::from(delay.get());
        let every = Duration::from_millis(milliseconds);
        let tick = move || stream.change(|progress| progress.advanced(count));
        let interval = set_interval_with_handle(tick, every).ok();
        on_cleanup(move || {
            if let Some(interval) = interval {
                interval.clear();
            }
        });
    });

    Effect::new(move |_| {
        run.track();
        if !should_notify.get() {
            return;
        }
        if let Some(on_complete) = on_complete {
            on_complete.run(());
        }
    });

    stream
}

/// The indices of the segments, which key them.
fn indices_of(segments: &[StreamSegment]) -> Vec<usize> {
    let indices = segments.iter().map(|segment| segment.index);
    indices.collect()
}

/// The text of the segment at `index`, as a text only when it has one:
/// Leptos writes an empty text as a space on the server.
fn segment_text_at(segments: &[StreamSegment], index: usize) -> Option<String> {
    let segment = segments.iter().find(|segment| segment.index == index)?;
    let is_empty = segment.text.is_empty();
    if is_empty {
        return None;
    }
    Some(segment.text.clone())
}

/// A text as a text only when it has one: Leptos writes an empty text as a
/// space on the server.
fn shown_text_of(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text.to_string())
}

/// The words of a reply as they arrive, each fading in.
#[component]
pub fn ResponseStreamSegments(
    #[prop(into)] segments: Signal<Vec<StreamSegment>>,
    /// How long each word takes to fade in, in milliseconds.
    #[prop(into, optional)]
    fade_duration: MaybeProp<u32>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let class_value = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["whitespace-pre-wrap", &caller_class])
    };
    let fade_style = move || {
        let duration = fade_duration.get().unwrap_or(DEFAULT_FADE_MS);
        format!("transition-duration:{duration}ms")
    };
    let indices = move || segments.with(|segments| indices_of(segments));
    // A segment keeps its element when its text grows, as a word of a text
    // still arriving does.
    let text_at = move |index: usize| segments.with(|segments| segment_text_at(segments, index));

    view! {
        <span class=class_value>
            <For each=indices key=|index| *index let:index>
                <span style=fade_style class=SEGMENT>
                    {move || text_at(index)}
                </span>
            </For>
        </span>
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
    #[prop(into)]
    text_stream: Signal<TextSource>,
    /// The element drawn around the text.
    #[prop(optional)]
    r#as: ResponseStreamAs,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Fade mode only: how long each word takes to appear, in milliseconds.
    #[prop(into, optional)]
    fade_duration: MaybeProp<u32>,
    /// Words that fade in, or characters as typed, the default.
    #[prop(into, optional)]
    mode: Signal<StreamMode>,
    /// From 1, slowest, to 100, fastest; 20 when not given.
    #[prop(into, optional)]
    speed: MaybeProp<u32>,
    /// Called once the whole text shows.
    #[prop(into, optional)]
    on_complete: Option<Callback<()>>,
    /// Milliseconds between two revealed pieces; overrides `speed`.
    #[prop(into, optional)]
    segment_delay: MaybeProp<u32>,
    /// Characters revealed at a time in typewriter mode; overrides `speed`.
    #[prop(into, optional)]
    character_chunk_size: MaybeProp<usize>,
) -> impl IntoView {
    let options = TextStreamOptions {
        text_stream,
        speed: Signal::derive(move || speed.get().unwrap_or(DEFAULT_SPEED)),
        mode,
        on_complete,
        segment_delay: Signal::derive(move || segment_delay.get()),
        character_chunk_size: Signal::derive(move || character_chunk_size.get()),
    };
    let stream = use_text_stream(options);
    let class_value = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["whitespace-pre-wrap", &caller_class])
    });
    let is_fade = move || mode.get() == StreamMode::Fade;
    let typed_text = move || stream.displayed_text.with(|text| shown_text_of(text));
    let content = move || {
        view! {
            <Show when=is_fade fallback=typed_text>
                <ResponseStreamSegments segments=stream.segments fade_duration=fade_duration />
            </Show>
        }
    };

    match r#as {
        ResponseStreamAs::Div => view! {
            <div data-slot="response-stream" class=class_value>
                {content()}
            </div>
        }
        .into_any(),
        ResponseStreamAs::P => view! {
            <p data-slot="response-stream" class=class_value>
                {content()}
            </p>
        }
        .into_any(),
        ResponseStreamAs::Span => view! {
            <span data-slot="response-stream" class=class_value>
                {content()}
            </span>
        }
        .into_any(),
    }
}
