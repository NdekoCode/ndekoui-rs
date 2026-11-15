//! The stream of a chat reply, as ndekoui's chat-response-stream reveals it:
//! how long it waits between two pieces, the pieces it reveals (words, or a
//! few characters at a time), and how far it has gone. The flavour crates
//! re-export it for their `use_text_stream`.

/// How fast a reply streams when nothing else is said, from 1, slowest, to
/// 100, fastest.
pub const DEFAULT_SPEED: u32 = 20;

const SLOWEST: u32 = 1;

const FASTEST: u32 = 100;

/// Speeds under this one reveal one character at a time.
const FIRST_CHUNKED_SPEED: u32 = 25;

/// How much faster a speed has to be for one more character at a time.
const SPEEDS_PER_CHARACTER: u32 = 10;

/// The milliseconds between two pieces at speed 1; a faster speed divides
/// them by its square root.
const SLOWEST_DELAY_MS: f64 = 100.0;

/// How a reply reveals itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StreamMode {
    /// A few characters at a time, as typed.
    #[default]
    Typewriter,
    /// A word at a time, each fading in.
    Fade,
}

/// One revealed piece of a reply, numbered from 0 in reading order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StreamSegment {
    /// The text of the piece, with the spaces that follow a word.
    pub text: String,
    /// Where the piece sits in the reply, which keys it in a list.
    pub index: usize,
}

fn clamped_speed_of(speed: u32) -> u32 {
    speed.clamp(SLOWEST, FASTEST)
}

/// The milliseconds between two revealed pieces: `segment_delay` when it is
/// given, else from `speed`, 100 ms at speed 1 down to 10 ms at speed 100.
pub fn delay_of(speed: u32, segment_delay: Option<u32>) -> u32 {
    if let Some(delay) = segment_delay {
        return delay;
    }
    let normalized = clamped_speed_of(speed);
    let speed = f64::from(normalized);
    let root = speed.sqrt();
    let exact = SLOWEST_DELAY_MS / root;
    let delay = exact.round();
    // Between 10 and 100, so the conversion keeps the value.
    delay as u32
}

/// The characters a typewriter reveals at a time: `character_chunk_size`
/// when it is given, at least one, else from `speed`, one under speed 25,
/// then one more every 10.
pub fn chunk_size_of(speed: u32, character_chunk_size: Option<usize>) -> usize {
    if let Some(size) = character_chunk_size {
        return size.max(1);
    }
    let normalized = clamped_speed_of(speed);
    if normalized < FIRST_CHUNKED_SPEED {
        return 1;
    }
    let above_first = normalized - FIRST_CHUNKED_SPEED;
    // Rounds half up, as JavaScript's `Math.round` does.
    let half_step = SPEEDS_PER_CHARACTER / 2;
    let rounded_up = above_first + half_step;
    let size = rounded_up / SPEEDS_PER_CHARACTER;
    let size = size.max(1);
    usize::try_from(size).unwrap_or(1)
}

/// Whether `character` is a space as JavaScript's `\s` reads it: Rust's
/// whitespace, but for the next line control, plus the byte order mark.
fn is_space(character: char) -> bool {
    let is_next_line = character == '\u{0085}';
    let is_byte_order_mark = character == '\u{feff}';
    let is_rust_space = character.is_whitespace();
    let is_shared_space = is_rust_space && !is_next_line;
    is_shared_space || is_byte_order_mark
}

/// The length in bytes of the run of spaces that starts `text`.
fn space_run_of(text: &str) -> usize {
    let end = text.find(|character: char| !is_space(character));
    end.unwrap_or(text.len())
}

/// The length in bytes of the word that starts `text`, with the spaces
/// that follow it.
fn word_run_of(text: &str) -> usize {
    let word_end = text.find(is_space);
    let word_end = word_end.unwrap_or(text.len());
    let after_word = &text[word_end..];
    let spaces = space_run_of(after_word);
    word_end + spaces
}

/// The words of a reply, each with the spaces that follow it, and the
/// spaces that open it as a piece of their own, so the pieces put back
/// together give the reply.
pub fn word_pieces_of(text: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let opening_spaces = space_run_of(rest);
        let is_space_piece = opening_spaces > 0;
        let mut length = opening_spaces;
        if !is_space_piece {
            length = word_run_of(rest);
        }
        let (piece, after) = rest.split_at(length);
        pieces.push(piece.to_string());
        rest = after;
    }
    pieces
}

/// A reply cut every `chunk_size` characters. It counts characters where
/// JavaScript counts UTF-16 units, so an emoji never splits in two.
pub fn character_pieces_of(text: &str, chunk_size: usize) -> Vec<String> {
    let size = chunk_size.max(1);
    let characters: Vec<char> = text.chars().collect();
    let chunks = characters.chunks(size);
    chunks.map(String::from_iter).collect()
}

/// The pieces a reply reveals in `mode`: words when it fades, else
/// `chunk_size` characters at a time.
pub fn pieces_of(text: &str, mode: StreamMode, chunk_size: usize) -> Vec<String> {
    if mode == StreamMode::Fade {
        return word_pieces_of(text);
    }
    character_pieces_of(text, chunk_size)
}

/// The first `revealed` pieces, or all of them when fewer are left.
pub fn revealed_pieces_of(pieces: &[String], revealed: usize) -> Vec<String> {
    let count = revealed.min(pieces.len());
    pieces[..count].to_vec()
}

/// The pieces numbered in reading order.
pub fn segments_of(pieces: &[String]) -> Vec<StreamSegment> {
    let numbered = pieces.iter().enumerate();
    let segments = numbered.map(|(index, text)| StreamSegment {
        text: text.clone(),
        index,
    });
    segments.collect()
}

/// How far the stream of a whole text has gone: the pieces revealed so
/// far, whether it is paused, and which run it is, which changes each time
/// it starts over so its timer starts over too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StreamProgress {
    revealed: usize,
    is_paused: bool,
    run: u32,
}

impl StreamProgress {
    /// How many pieces are revealed.
    pub fn revealed(self) -> usize {
        self.revealed
    }

    /// Whether the stream waits for `resumed`.
    pub fn is_paused(self) -> bool {
        self.is_paused
    }

    /// Which run this is: a timer that reads it starts over on each run.
    pub fn run(self) -> u32 {
        self.run
    }

    /// Every piece is revealed.
    pub fn is_done(self, piece_count: usize) -> bool {
        self.revealed >= piece_count
    }

    /// Nothing is left to reveal for now: the stream is paused or done.
    pub fn is_idle(self, piece_count: usize) -> bool {
        let is_done = self.is_done(piece_count);
        self.is_paused || is_done
    }

    /// One more piece revealed, up to `piece_count`.
    pub fn advanced(self, piece_count: usize) -> Self {
        let next = self.revealed + 1;
        Self {
            revealed: next.min(piece_count),
            ..self
        }
    }

    /// Back to no piece revealed, running, in the same run.
    pub fn reset(self) -> Self {
        Self {
            revealed: 0,
            is_paused: false,
            run: self.run,
        }
    }

    /// Back to no piece revealed, in a new run.
    pub fn restarted(self) -> Self {
        let reset = self.reset();
        let run = self.run.wrapping_add(1);
        Self { run, ..reset }
    }

    /// Paused where it is.
    pub fn paused(self) -> Self {
        Self {
            is_paused: true,
            ..self
        }
    }

    /// Running again from where it paused.
    pub fn resumed(self) -> Self {
        Self {
            is_paused: false,
            ..self
        }
    }
}

/// The progress of a stream with the source it belongs to: a stream given
/// another source starts over, in the same run, as soon as it reads it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourcedProgress<S> {
    source: S,
    progress: StreamProgress,
}

impl<S: Clone + PartialEq> SourcedProgress<S> {
    /// No piece of `source` revealed yet.
    pub fn new(source: S) -> Self {
        Self {
            source,
            progress: StreamProgress::default(),
        }
    }

    /// The progress for `source`: this one, or a fresh one in the same run
    /// when the source changed.
    pub fn progress_for(&self, source: &S) -> StreamProgress {
        let is_same_source = self.source == *source;
        if is_same_source {
            return self.progress;
        }
        self.progress.reset()
    }

    /// Applies `change` to the progress for `source`, after starting over
    /// when the source changed.
    pub fn change(&mut self, source: &S, change: impl FnOnce(StreamProgress) -> StreamProgress) {
        let current = self.progress_for(source);
        self.source = source.clone();
        self.progress = change(current);
    }
}
