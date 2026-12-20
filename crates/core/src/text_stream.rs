pub const DEFAULT_SPEED: u32 = 20;

const SLOWEST: u32 = 1;

const FASTEST: u32 = 100;

const FIRST_CHUNKED_SPEED: u32 = 25;

const SPEEDS_PER_CHARACTER: u32 = 10;

const SLOWEST_DELAY_MS: f64 = 100.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StreamMode {
    #[default]
    Typewriter,
    Fade,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StreamSegment {
    pub text: String,
    pub index: usize,
}

fn clamped_speed_of(speed: u32) -> u32 {
    speed.clamp(SLOWEST, FASTEST)
}

pub fn delay_of(speed: u32, segment_delay: Option<u32>) -> u32 {
    if let Some(delay) = segment_delay {
        return delay;
    }
    let normalized = clamped_speed_of(speed);
    let speed = f64::from(normalized);
    let root = speed.sqrt();
    let exact = SLOWEST_DELAY_MS / root;
    let delay = exact.round();
    delay as u32
}

pub fn chunk_size_of(speed: u32, character_chunk_size: Option<usize>) -> usize {
    if let Some(size) = character_chunk_size {
        return size.max(1);
    }
    let normalized = clamped_speed_of(speed);
    if normalized < FIRST_CHUNKED_SPEED {
        return 1;
    }
    let above_first = normalized - FIRST_CHUNKED_SPEED;
    let half_step = SPEEDS_PER_CHARACTER / 2;
    let rounded_up = above_first + half_step;
    let size = rounded_up / SPEEDS_PER_CHARACTER;
    let size = size.max(1);
    usize::try_from(size).unwrap_or(1)
}

fn is_space(character: char) -> bool {
    let is_next_line = character == '\u{0085}';
    let is_byte_order_mark = character == '\u{feff}';
    let is_rust_space = character.is_whitespace();
    let is_shared_space = is_rust_space && !is_next_line;
    is_shared_space || is_byte_order_mark
}

fn space_run_of(text: &str) -> usize {
    let end = text.find(|character: char| !is_space(character));
    end.unwrap_or(text.len())
}

fn word_run_of(text: &str) -> usize {
    let word_end = text.find(is_space);
    let word_end = word_end.unwrap_or(text.len());
    let after_word = &text[word_end..];
    let spaces = space_run_of(after_word);
    word_end + spaces
}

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

pub fn character_pieces_of(text: &str, chunk_size: usize) -> Vec<String> {
    let size = chunk_size.max(1);
    let characters: Vec<char> = text.chars().collect();
    let chunks = characters.chunks(size);
    chunks.map(String::from_iter).collect()
}

pub fn pieces_of(text: &str, mode: StreamMode, chunk_size: usize) -> Vec<String> {
    if mode == StreamMode::Fade {
        return word_pieces_of(text);
    }
    character_pieces_of(text, chunk_size)
}

pub fn revealed_pieces_of(pieces: &[String], revealed: usize) -> Vec<String> {
    let count = revealed.min(pieces.len());
    pieces[..count].to_vec()
}

pub fn segments_of(pieces: &[String]) -> Vec<StreamSegment> {
    let numbered = pieces.iter().enumerate();
    let segments = numbered.map(|(index, text)| StreamSegment {
        text: text.clone(),
        index,
    });
    segments.collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StreamProgress {
    revealed: usize,
    is_paused: bool,
    run: u32,
}

impl StreamProgress {
    pub fn revealed(self) -> usize {
        self.revealed
    }

    pub fn is_paused(self) -> bool {
        self.is_paused
    }

    pub fn run(self) -> u32 {
        self.run
    }

    pub fn is_done(self, piece_count: usize) -> bool {
        self.revealed >= piece_count
    }

    pub fn is_idle(self, piece_count: usize) -> bool {
        let is_done = self.is_done(piece_count);
        self.is_paused || is_done
    }

    pub fn advanced(self, piece_count: usize) -> Self {
        let next = self.revealed + 1;
        Self {
            revealed: next.min(piece_count),
            ..self
        }
    }

    pub fn reset(self) -> Self {
        Self {
            revealed: 0,
            is_paused: false,
            run: self.run,
        }
    }

    pub fn restarted(self) -> Self {
        let reset = self.reset();
        let run = self.run.wrapping_add(1);
        Self { run, ..reset }
    }

    pub fn paused(self) -> Self {
        Self {
            is_paused: true,
            ..self
        }
    }

    pub fn resumed(self) -> Self {
        Self {
            is_paused: false,
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourcedProgress<S> {
    source: S,
    progress: StreamProgress,
}

impl<S: Clone + PartialEq> SourcedProgress<S> {
    pub fn new(source: S) -> Self {
        Self {
            source,
            progress: StreamProgress::default(),
        }
    }

    pub fn progress_for(&self, source: &S) -> StreamProgress {
        let is_same_source = self.source == *source;
        if is_same_source {
            return self.progress;
        }
        self.progress.reset()
    }

    pub fn change(&mut self, source: &S, change: impl FnOnce(StreamProgress) -> StreamProgress) {
        let current = self.progress_for(source);
        self.source = source.clone();
        self.progress = change(current);
    }
}
