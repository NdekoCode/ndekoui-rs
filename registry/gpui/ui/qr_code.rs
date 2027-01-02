use gpui::Role;
use ndekoui_gpui::icons::ink;
use ndekoui_gpui::prelude::*;

const QUIET_ZONE: usize = 4;

const BYTE_MODE: usize = 0b0100;

const PADS: [u8; 2] = [0xEC, 0x11];

const FIELD_POLYNOMIAL: u16 = 0x11D;

const FORMAT_POLYNOMIAL: usize = 0x537;

const FORMAT_MASK: usize = 0x5412;

const VERSION_POLYNOMIAL: usize = 0x1F25;

const FIRST_VERSION_WITH_INFO: usize = 7;

const FIRST_VERSION_WITH_LONG_COUNT: usize = 10;

const TIMING_LINE: usize = 6;

const MASK_COUNT: usize = 8;

const FINDER_LIKE: [bool; 11] = [
    true, false, true, true, true, false, true, false, false, false, false,
];

const FINDER_LIKE_REVERSED: [bool; 11] = [
    false, false, false, false, true, false, true, true, true, false, true,
];

struct Version {
    number: usize,
    total_words: usize,
    check_words: usize,
    blocks: usize,
    alignments: &'static [usize],
}

const VERSIONS: [Version; 10] = [
    Version {
        number: 1,
        total_words: 26,
        check_words: 10,
        blocks: 1,
        alignments: &[],
    },
    Version {
        number: 2,
        total_words: 44,
        check_words: 16,
        blocks: 1,
        alignments: &[6, 18],
    },
    Version {
        number: 3,
        total_words: 70,
        check_words: 26,
        blocks: 1,
        alignments: &[6, 22],
    },
    Version {
        number: 4,
        total_words: 100,
        check_words: 18,
        blocks: 2,
        alignments: &[6, 26],
    },
    Version {
        number: 5,
        total_words: 134,
        check_words: 24,
        blocks: 2,
        alignments: &[6, 30],
    },
    Version {
        number: 6,
        total_words: 172,
        check_words: 16,
        blocks: 4,
        alignments: &[6, 34],
    },
    Version {
        number: 7,
        total_words: 196,
        check_words: 18,
        blocks: 4,
        alignments: &[6, 22, 38],
    },
    Version {
        number: 8,
        total_words: 242,
        check_words: 22,
        blocks: 4,
        alignments: &[6, 24, 42],
    },
    Version {
        number: 9,
        total_words: 292,
        check_words: 22,
        blocks: 5,
        alignments: &[6, 26, 46],
    },
    Version {
        number: 10,
        total_words: 346,
        check_words: 26,
        blocks: 5,
        alignments: &[6, 28, 50],
    },
];

impl Version {
    fn size(&self) -> usize {
        self.number * 4 + 17
    }

    fn data_words(&self) -> usize {
        let check_total = self.check_words * self.blocks;
        self.total_words - check_total
    }

    fn count_width(&self) -> usize {
        if self.number >= FIRST_VERSION_WITH_LONG_COUNT {
            return 16;
        }
        8
    }

    fn holds(&self, byte_count: usize) -> bool {
        let header = self.count_width() + 4;
        let needed = header + byte_count * 8;
        let room = self.data_words() * 8;
        needed <= room
    }
}

#[derive(Clone)]
struct Grid {
    size: usize,
    dark: Vec<bool>,
    fixed: Vec<bool>,
}

impl Grid {
    fn new(size: usize) -> Self {
        let count = size * size;
        Self {
            size,
            dark: vec![false; count],
            fixed: vec![false; count],
        }
    }

    fn index(&self, x: usize, y: usize) -> usize {
        y * self.size + x
    }

    fn is_dark(&self, x: usize, y: usize) -> bool {
        let index = self.index(x, y);
        self.dark[index]
    }

    fn is_fixed(&self, x: usize, y: usize) -> bool {
        let index = self.index(x, y);
        self.fixed[index]
    }

    fn paint(&mut self, x: usize, y: usize, is_dark: bool) {
        let index = self.index(x, y);
        self.dark[index] = is_dark;
    }

    fn fix(&mut self, x: usize, y: usize, is_dark: bool) {
        let index = self.index(x, y);
        self.dark[index] = is_dark;
        self.fixed[index] = true;
    }
}

fn bit_of(value: usize, position: usize) -> bool {
    let shifted = value >> position;
    shifted & 1 == 1
}

fn push_bits(bits: &mut Vec<bool>, value: usize, width: usize) {
    for position in (0..width).rev() {
        bits.push(bit_of(value, position));
    }
}

fn word_of(bits: &[bool]) -> u8 {
    let mut word = 0;
    for bit in bits {
        word <<= 1;
        word |= u8::from(*bit);
    }
    word
}

fn data_words_of(bytes: &[u8], version: &Version) -> Vec<u8> {
    let word_count = version.data_words();
    let mut bits = Vec::new();
    push_bits(&mut bits, BYTE_MODE, 4);
    push_bits(&mut bits, bytes.len(), version.count_width());
    for byte in bytes {
        push_bits(&mut bits, usize::from(*byte), 8);
    }
    let room = (word_count * 8).saturating_sub(bits.len());
    push_bits(&mut bits, 0, room.min(4));
    let padded_length = bits.len().next_multiple_of(8);
    bits.resize(padded_length, false);
    let mut words: Vec<u8> = bits.chunks(8).map(word_of).collect();
    let missing = word_count.saturating_sub(words.len());
    let pads = PADS.iter().cycle().take(missing);
    words.extend(pads);
    words
}

fn multiply(left: u8, right: u8) -> u8 {
    let mut product = 0_u16;
    for position in (0..8).rev() {
        let carry = product >> 7;
        product <<= 1;
        product ^= carry * FIELD_POLYNOMIAL;
        let bit = (right >> position) & 1;
        product ^= u16::from(bit) * u16::from(left);
    }
    product as u8
}

fn generator_of(degree: usize) -> Vec<u8> {
    let mut generator = vec![0_u8; degree];
    generator[degree - 1] = 1;
    let mut root = 1;
    for _ in 0..degree {
        for index in 0..degree {
            let product = multiply(generator[index], root);
            let next = generator.get(index + 1).copied();
            generator[index] = product ^ next.unwrap_or(0);
        }
        root = multiply(root, 2);
    }
    generator
}

fn check_words_of(data: &[u8], generator: &[u8]) -> Vec<u8> {
    let degree = generator.len();
    let mut remainder = vec![0_u8; degree];
    for word in data {
        let factor = word ^ remainder[0];
        remainder.rotate_left(1);
        remainder[degree - 1] = 0;
        for (slot, coefficient) in remainder.iter_mut().zip(generator) {
            *slot ^= multiply(*coefficient, factor);
        }
    }
    remainder
}

fn blocks_of(data: &[u8], version: &Version) -> Vec<Vec<u8>> {
    let long_count = version.total_words % version.blocks;
    let short_count = version.blocks - long_count;
    let short_length = version.data_words() / version.blocks;
    let short_total = short_count * short_length;
    let (short_data, long_data) = data.split_at(short_total);
    let short_blocks = short_data.chunks(short_length);
    let long_blocks = long_data.chunks(short_length + 1);
    short_blocks
        .chain(long_blocks)
        .map(<[u8]>::to_vec)
        .collect()
}

fn interleaved_of(blocks: &[Vec<u8>]) -> Vec<u8> {
    let longest = blocks.iter().map(Vec::len).max().unwrap_or(0);
    let mut words: Vec<u8> = Vec::new();
    for index in 0..longest {
        let column = blocks.iter().filter_map(|block| block.get(index));
        words.extend(column);
    }
    words
}

fn all_words_of(bytes: &[u8], version: &Version) -> Vec<u8> {
    let data = data_words_of(bytes, version);
    let blocks = blocks_of(&data, version);
    let generator = generator_of(version.check_words);
    let checks: Vec<Vec<u8>> = blocks
        .iter()
        .map(|block| check_words_of(block, &generator))
        .collect();
    let mut words = interleaved_of(&blocks);
    let check_words = interleaved_of(&checks);
    words.extend(check_words);
    words
}

fn fix_timing(grid: &mut Grid) {
    for step in 0..grid.size {
        let is_dark = step % 2 == 0;
        grid.fix(step, TIMING_LINE, is_dark);
        grid.fix(TIMING_LINE, step, is_dark);
    }
}

fn fix_finder(grid: &mut Grid, center_x: usize, center_y: usize) {
    let size = grid.size;
    let first_x = center_x.saturating_sub(4);
    let first_y = center_y.saturating_sub(4);
    let end_x = size.min(center_x + 5);
    let end_y = size.min(center_y + 5);
    for y in first_y..end_y {
        for x in first_x..end_x {
            let distance = x.abs_diff(center_x).max(y.abs_diff(center_y));
            let is_light = matches!(distance, 2 | 4);
            grid.fix(x, y, !is_light);
        }
    }
}

fn fix_alignment(grid: &mut Grid, center_x: usize, center_y: usize) {
    for y in center_y - 2..=center_y + 2 {
        for x in center_x - 2..=center_x + 2 {
            let distance = x.abs_diff(center_x).max(y.abs_diff(center_y));
            grid.fix(x, y, distance != 1);
        }
    }
}

fn fix_alignments(grid: &mut Grid, centers: &[usize]) {
    for center_y in centers {
        for center_x in centers {
            let is_under_finder = is_finder_corner(grid.size, *center_x, *center_y);
            if is_under_finder {
                continue;
            }
            fix_alignment(grid, *center_x, *center_y);
        }
    }
}

fn is_finder_corner(size: usize, x: usize, y: usize) -> bool {
    let near = TIMING_LINE;
    let far = size - 7;
    let corners = [(near, near), (far, near), (near, far)];
    corners.contains(&(x, y))
}

fn format_bits_of(mask: usize) -> usize {
    let mut remainder = mask;
    for _ in 0..10 {
        let carry = remainder >> 9;
        remainder <<= 1;
        remainder ^= carry * FORMAT_POLYNOMIAL;
    }
    let bits = (mask << 10) | remainder;
    bits ^ FORMAT_MASK
}

fn fix_format(grid: &mut Grid, mask: usize) {
    let bits = format_bits_of(mask);
    let size = grid.size;
    for position in 0..6 {
        grid.fix(8, position, bit_of(bits, position));
    }
    grid.fix(8, 7, bit_of(bits, 6));
    grid.fix(8, 8, bit_of(bits, 7));
    grid.fix(7, 8, bit_of(bits, 8));
    for position in 9..15 {
        grid.fix(14 - position, 8, bit_of(bits, position));
    }
    for position in 0..8 {
        grid.fix(size - 1 - position, 8, bit_of(bits, position));
    }
    for position in 8..15 {
        grid.fix(8, size - 15 + position, bit_of(bits, position));
    }
    grid.fix(8, size - 8, true);
}

fn version_bits_of(number: usize) -> usize {
    let mut remainder = number;
    for _ in 0..12 {
        let carry = remainder >> 11;
        remainder <<= 1;
        remainder ^= carry * VERSION_POLYNOMIAL;
    }
    (number << 12) | remainder
}

fn fix_version(grid: &mut Grid, number: usize) {
    if number < FIRST_VERSION_WITH_INFO {
        return;
    }
    let bits = version_bits_of(number);
    for position in 0..18 {
        let is_dark = bit_of(bits, position);
        let far = grid.size - 11 + position % 3;
        let near = position / 3;
        grid.fix(far, near, is_dark);
        grid.fix(near, far, is_dark);
    }
}

fn frame_of(version: &Version) -> Grid {
    let size = version.size();
    let mut grid = Grid::new(size);
    fix_timing(&mut grid);
    fix_finder(&mut grid, 3, 3);
    fix_finder(&mut grid, size - 4, 3);
    fix_finder(&mut grid, 3, size - 4);
    fix_alignments(&mut grid, version.alignments);
    fix_format(&mut grid, 0);
    fix_version(&mut grid, version.number);
    grid
}

fn column_pairs_of(size: usize) -> Vec<usize> {
    let after_timing = (TIMING_LINE + 2..size).rev().step_by(2);
    let before_timing = [5, 3, 1];
    after_timing.chain(before_timing).collect()
}

fn rows_of(size: usize, goes_up: bool) -> Vec<usize> {
    let mut rows: Vec<usize> = (0..size).collect();
    if goes_up {
        rows.reverse();
    }
    rows
}

fn place_words(grid: &mut Grid, words: &[u8]) {
    let mut bits = Vec::new();
    for word in words {
        push_bits(&mut bits, usize::from(*word), 8);
    }
    let mut bits = bits.into_iter();
    for (pair, right) in column_pairs_of(grid.size).into_iter().enumerate() {
        let goes_up = pair % 2 == 0;
        for y in rows_of(grid.size, goes_up) {
            for x in [right, right - 1] {
                if grid.is_fixed(x, y) {
                    continue;
                }
                let is_dark = bits.next().unwrap_or(false);
                grid.paint(x, y, is_dark);
            }
        }
    }
}

fn is_flipped(mask: usize, x: usize, y: usize) -> bool {
    let product = x * y;
    let value = match mask {
        0 => (x + y) % 2,
        1 => y % 2,
        2 => x % 3,
        3 => (x + y) % 3,
        4 => (x / 3 + y / 2) % 2,
        5 => product % 2 + product % 3,
        6 => (product % 2 + product % 3) % 2,
        _ => ((x + y) % 2 + product % 3) % 2,
    };
    value == 0
}

fn masked_of(grid: &Grid, mask: usize) -> Grid {
    let mut masked = grid.clone();
    for y in 0..grid.size {
        for x in 0..grid.size {
            let is_free = !grid.is_fixed(x, y);
            let should_flip = is_free && is_flipped(mask, x, y);
            if should_flip {
                masked.paint(x, y, !grid.is_dark(x, y));
            }
        }
    }
    fix_format(&mut masked, mask);
    masked
}

fn lines_of(grid: &Grid) -> Vec<Vec<bool>> {
    let mut lines = Vec::new();
    for first in 0..grid.size {
        let row = (0..grid.size).map(|second| grid.is_dark(second, first));
        lines.push(row.collect());
        let column = (0..grid.size).map(|second| grid.is_dark(first, second));
        lines.push(column.collect());
    }
    lines
}

fn run_penalty_of(line: &[bool]) -> usize {
    let runs = line.chunk_by(|left, right| left == right);
    let long_runs = runs.filter(|run| run.len() >= 5);
    long_runs.map(|run| run.len() - 2).sum()
}

fn is_finder_like(window: &[bool]) -> bool {
    let is_forward = window == FINDER_LIKE;
    let is_reversed = window == FINDER_LIKE_REVERSED;
    is_forward || is_reversed
}

fn finder_penalty_of(line: &[bool]) -> usize {
    let windows = line.windows(FINDER_LIKE.len());
    let matches = windows.filter(|window| is_finder_like(window));
    matches.count() * 40
}

fn is_plain_square(grid: &Grid, x: usize, y: usize) -> bool {
    let corner = grid.is_dark(x, y);
    let others = [
        grid.is_dark(x + 1, y),
        grid.is_dark(x, y + 1),
        grid.is_dark(x + 1, y + 1),
    ];
    others.iter().all(|other| *other == corner)
}

fn square_penalty_of(grid: &Grid) -> usize {
    let last = grid.size - 1;
    let mut count = 0;
    for y in 0..last {
        let squares = (0..last).filter(|x| is_plain_square(grid, *x, y));
        count += squares.count();
    }
    count * 3
}

fn balance_penalty_of(grid: &Grid) -> usize {
    let total = grid.dark.len();
    let dark = grid.dark.iter().filter(|is_dark| **is_dark).count();
    let distance = (dark * 20).abs_diff(total * 10);
    let steps = distance / total;
    steps * 10
}

fn penalty_of(grid: &Grid) -> usize {
    let lines = lines_of(grid);
    let runs: usize = lines.iter().map(|line| run_penalty_of(line)).sum();
    let finders: usize = lines.iter().map(|line| finder_penalty_of(line)).sum();
    let squares = square_penalty_of(grid);
    let balance = balance_penalty_of(grid);
    runs + finders + squares + balance
}

fn grid_of(text: &str) -> Option<Grid> {
    let bytes = text.as_bytes();
    let version = VERSIONS.iter().find(|version| version.holds(bytes.len()))?;
    let words = all_words_of(bytes, version);
    let mut grid = frame_of(version);
    place_words(&mut grid, &words);
    let candidates = (0..MASK_COUNT).map(|mask| masked_of(&grid, mask));
    candidates.min_by_key(penalty_of)
}

fn row_path_of(grid: &Grid, y: usize) -> String {
    let row: Vec<bool> = (0..grid.size).map(|x| grid.is_dark(x, y)).collect();
    let mut path = String::new();
    let mut x = 0;
    for run in row.chunk_by(|left, right| left == right) {
        let length = run.len();
        if run[0] {
            let bar = format!("M{x} {y}h{length}v1h-{length}z");
            path.push_str(&bar);
        }
        x += length;
    }
    path
}

fn drawing_of(text: &str) -> Option<String> {
    let grid = grid_of(text)?;
    let side = grid.size + QUIET_ZONE * 2;
    let path: String = (0..grid.size).map(|y| row_path_of(&grid, y)).collect();
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-{QUIET_ZONE} -{QUIET_ZONE} {side} {side}" shape-rendering="crispEdges"><path d="{path}"/></svg>"#
    );
    Some(drawing)
}

#[derive(Clone)]
struct Drawn {
    text: SharedString,
    drawing: Option<String>,
}

impl Drawn {
    fn of(text: SharedString) -> Self {
        let drawing = drawing_of(&text);
        Self { text, drawing }
    }
}

/// Finding the best mask takes a while, so a code is drawn once per text.
#[track_caller]
fn use_drawing(window: &mut Window, cx: &mut App, text: SharedString) -> Option<String> {
    let first = text.clone();
    let drawn = use_hook(window, cx, || CopyValue::new(Drawn::of(first)));
    let has_changed = drawn.peek().text != text;
    if has_changed {
        drawn.set(Drawn::of(text));
    }
    drawn.peek().drawing.clone()
}

const TOO_LONG: &str = "This text is too long for a QR code";

fn square() -> Look {
    Look::new()
        .size_40()
        .flex_shrink_0()
        .rounded(theme().radius_lg)
}

fn plate() -> Look {
    let theme = theme();
    square()
        .bg(theme.card)
        .text_color(theme.foreground)
        .dark(move |look| look.bg(theme.foreground).text_color(theme.background))
}

fn refusal() -> Look {
    let theme = theme();
    square()
        .bg(theme.foreground.opacity(0.04))
        .text_color(theme.muted_foreground)
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .text_center()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
}

pub struct QrCode {
    key: Key,
    value: SharedString,
    label: SharedString,
    look: Look,
}

component!(QrCode);
ndekoui_gpui::default_new!(QrCode);

impl QrCode {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: SharedString::default(),
            label: SharedString::default(),
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for QrCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let code = div().id("qr-code");
        let Some(drawing) = use_drawing(window, cx, self.value) else {
            let look = cn([refusal(), self.look]);
            return code.look(look).child(TOO_LONG);
        };
        let look = cn([plate(), self.look]);
        code.look(look)
            .role(Role::Image)
            .aria_label(self.label)
            .child(ink(drawing))
    }
}
