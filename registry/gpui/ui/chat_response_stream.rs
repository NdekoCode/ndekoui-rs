#![allow(dead_code, reason = "a project uses only some of the parts")]

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_stream::{
    DEFAULT_SPEED, SourcedProgress, StreamProgress, chunk_size_of, delay_of, pieces_of,
    revealed_pieces_of, segments_of,
};
use ndekoui_gpui::time::Ticker;

pub use ndekoui_gpui::text_stream::{StreamMode, StreamSegment};

use crate::components::ui::streamed_text::FadingText;

const DEFAULT_FADE_MS: u32 = 150;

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
            Self::Arriving { text, .. } => text.get(),
        }
    }

    fn has_arrived(&self) -> bool {
        match self {
            Self::Text(_) => false,
            Self::Arriving { is_done, .. } => is_done.get(),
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
    state: StreamState,
    latest_source: CopyValue<TextSource>,
    change: impl FnOnce(StreamProgress) -> StreamProgress,
) {
    let source = latest_source.get();
    state.with_mut(|sourced| sourced.change(&source, change));
}

fn advance(state: StreamState, latest_source: CopyValue<TextSource>, piece_count: usize) -> bool {
    let source = latest_source.get();
    state.with_mut(|sourced| {
        sourced.change(&source, |progress| progress.advanced(piece_count));
        let progress = sourced.progress_for(&source);
        progress.is_done(piece_count)
    })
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

fn stop(ticker: CopyValue<Option<Task>>) {
    let running = ticker.write().take();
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

#[track_caller]
pub fn use_text_stream(
    window: &mut Window,
    cx: &mut App,
    options: TextStreamOptions,
) -> TextStream {
    let TextStreamOptions {
        text_stream,
        speed,
        mode,
        on_complete,
        segment_delay,
        character_chunk_size,
    } = options;
    let first_source = text_stream.clone();
    let state = use_signal(window, cx, || SourcedProgress::new(first_source));
    let latest_source = use_hook(window, cx, || CopyValue::new(text_stream.clone()));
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
    let ticker = use_hook(window, cx, || CopyValue::new(None::<Task>));

    let timing = (is_whole_text, is_idle, delay, piece_count, run);
    use_reactive_effect(
        window,
        cx,
        timing,
        move |(is_whole_text, is_idle, delay, piece_count, _run)| {
            stop(ticker);
            let has_nothing_to_play = !is_whole_text || is_idle;
            if has_nothing_to_play {
                return;
            }
            let task = spawn(tick(state, latest_source, delay, piece_count));
            ticker.set(Some(task));
        },
    );
    use_drop(window, cx, move || stop(ticker));

    let notifying = (should_notify, run);
    use_reactive_effect(window, cx, notifying, move |(should_notify, _run)| {
        if !should_notify {
            return;
        }
        if let Some(on_complete) = &on_complete {
            on_complete.call(());
        }
    });

    TextStream {
        displayed_text,
        segments,
        is_complete,
        is_paused: progress.is_paused(),
        state,
        latest_source,
    }
}

pub struct ResponseStreamSegments {
    key: Key,
    segments: Vec<StreamSegment>,
    fade_duration: Option<u32>,
    look: Look,
}

component!(ResponseStreamSegments);
ndekoui_gpui::default_new!(ResponseStreamSegments);

impl ResponseStreamSegments {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            segments: Vec::new(),
            fade_duration: None,
            look: Look::new(),
        }
    }

    pub fn segments(mut self, segments: Vec<StreamSegment>) -> Self {
        self.segments = segments;
        self
    }

    pub fn fade_duration(mut self, fade_duration: impl Into<Option<u32>>) -> Self {
        self.fade_duration = fade_duration.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ResponseStreamSegments {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let duration = self.fade_duration.unwrap_or(DEFAULT_FADE_MS);
        let segments = self.segments.into_iter();
        let pieces: Vec<String> = segments.map(|segment| segment.text).collect();
        let shown = pieces.len();
        FadingText::new()
            .pieces(pieces)
            .shown(shown)
            .fade_ms(duration)
            .look(self.look)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResponseStreamAs {
    #[default]
    Div,
    P,
    Span,
}

pub struct ResponseStream {
    key: Key,
    text_stream: TextSource,
    r#as: ResponseStreamAs,
    look: Look,
    fade_duration: Option<u32>,
    mode: StreamMode,
    speed: u32,
    on_complete: Option<Callback<()>>,
    segment_delay: Option<u32>,
    character_chunk_size: Option<usize>,
}

component!(ResponseStream);
ndekoui_gpui::default_new!(ResponseStream);

impl ResponseStream {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text_stream: TextSource::default(),
            r#as: ResponseStreamAs::default(),
            look: Look::new(),
            fade_duration: None,
            mode: StreamMode::default(),
            speed: DEFAULT_SPEED,
            on_complete: None,
            segment_delay: None,
            character_chunk_size: None,
        }
    }

    pub fn text_stream(mut self, text_stream: impl Into<TextSource>) -> Self {
        self.text_stream = text_stream.into();
        self
    }

    pub fn r#as(mut self, r#as: ResponseStreamAs) -> Self {
        self.r#as = r#as;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn fade_duration(mut self, fade_duration: impl Into<Option<u32>>) -> Self {
        self.fade_duration = fade_duration.into();
        self
    }

    pub fn mode(mut self, mode: StreamMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn speed(mut self, speed: u32) -> Self {
        self.speed = speed;
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Some(Callback::new(on_complete));
        self
    }

    pub fn segment_delay(mut self, segment_delay: impl Into<Option<u32>>) -> Self {
        self.segment_delay = segment_delay.into();
        self
    }

    pub fn character_chunk_size(mut self, character_chunk_size: impl Into<Option<usize>>) -> Self {
        self.character_chunk_size = character_chunk_size.into();
        self
    }
}

impl RenderOnce for ResponseStream {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = TextStreamOptions {
            text_stream: self.text_stream,
            speed: self.speed,
            mode: self.mode,
            on_complete: self.on_complete,
            segment_delay: self.segment_delay,
            character_chunk_size: self.character_chunk_size,
        };
        let stream = use_text_stream(window, cx, options);
        let is_fade = self.mode == StreamMode::Fade;
        if is_fade {
            let segments = ResponseStreamSegments::new()
                .segments(stream.segments)
                .fade_duration(self.fade_duration);
            return div().look(self.look).child(segments);
        }
        div().look(self.look).child(stream.displayed_text)
    }
}
