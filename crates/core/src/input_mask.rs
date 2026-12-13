//! Input masks, as `use-mask-input` 3.14.3 lays them on an input with
//! Inputmask 5.0.10: the input takes only what each slot of the mask
//! accepts, writes the mask's literals itself, steps the caret over them,
//! and shows the empty slots with a placeholder character while it has the
//! focus.
//!
//! Only what ndekoui's masks use: `9` (a number), `A` (a letter, written in
//! capitals) and literal characters, a placeholder of one character or
//! none, insert mode, and a mask never shown on hover. Optional parts,
//! quantifiers, alternations, aliases and the other definitions are not
//! read: their characters count as literals.
//!
//! Positions are slots of the mask, as Inputmask counts them: with an
//! empty placeholder, the text an empty slot leaves out shifts the caret
//! the same way.

const BACKSPACE: &str = "Backspace";
const DELETE: &str = "Delete";
const END: &str = "End";
const PAGE_DOWN: &str = "PageDown";
const HOME: &str = "Home";
const PAGE_UP: &str = "PageUp";
const ESCAPE: &str = "Escape";
/// Inputmask's `skipOptionalPartCharacter`: typed on a literal, it writes
/// that literal.
const SKIP_CHARACTER: char = ' ';
/// No slot: Inputmask's `-1`.
const NONE: isize = -1;

/// What a slot of the mask takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    /// A character the mask writes itself, such as `:` or a space.
    Literal(char),
    /// `9`: a number, as `\p{N}`.
    Digit,
    /// `A`: a letter of Inputmask's set, written in capitals.
    Letter,
}

impl Slot {
    fn of(character: char) -> Self {
        match character {
            '9' => Slot::Digit,
            'A' => Slot::Letter,
            other => Slot::Literal(other),
        }
    }

    /// Inputmask's `def`: a number has the symbol of `*`.
    fn symbol(self) -> char {
        match self {
            Slot::Literal(literal) => literal,
            Slot::Digit => '*',
            Slot::Letter => 'A',
        }
    }

    fn is_entry(self) -> bool {
        !matches!(self, Slot::Literal(_))
    }

    fn accepts(self, character: char) -> bool {
        match self {
            Slot::Literal(literal) => character == literal,
            Slot::Digit => is_mask_digit(character),
            Slot::Letter => is_mask_letter(character),
        }
    }

    /// The character the slot holds for `character`: its literal, or the
    /// letter in capitals.
    fn written(self, character: char) -> char {
        match self {
            Slot::Literal(literal) => literal,
            Slot::Digit => character,
            Slot::Letter => upper_of(character),
        }
    }
}

/// `\p{N}`, read one UTF-16 unit at a time as Inputmask reads a text.
fn is_mask_digit(character: char) -> bool {
    let is_single_unit = character.len_utf16() == 1;
    is_single_unit && character.is_numeric()
}

/// The letters of Inputmask's `A`: `A` to `Z` and `a` to `z`, U+0410 to
/// U+044F, U+0401, U+0451, U+00C0 to U+00FF, and U+00B5.
fn is_mask_letter(character: char) -> bool {
    let is_latin = character.is_ascii_alphabetic();
    let is_cyrillic = ('\u{410}'..='\u{44f}').contains(&character);
    let is_yo = character == '\u{401}' || character == '\u{451}';
    let is_latin_one = ('\u{c0}'..='\u{ff}').contains(&character);
    let is_micro = character == '\u{b5}';
    is_latin || is_cyrillic || is_yo || is_latin_one || is_micro
}

/// The capital of `character`, its first character when it has several.
fn upper_of(character: char) -> char {
    let mut upper = character.to_uppercase();
    let first = upper.next();
    first.unwrap_or(character)
}

fn signed(position: usize) -> isize {
    isize::try_from(position).unwrap_or(isize::MAX)
}

fn unsigned(position: isize) -> usize {
    usize::try_from(position).unwrap_or(0)
}

/// Where the page puts a caret asked for at `position`: no further than
/// the end of `text`.
fn caret_in(text: &str, position: isize) -> isize {
    let length = text.chars().count();
    let end = signed(length);
    position.min(end)
}

/// The characters of `text` from `start` on, `count` of them at most.
fn part_of(text: &str, start: usize, count: usize) -> String {
    let characters = text.chars();
    let from_start = characters.skip(start);
    let taken = from_start.take(count);
    taken.collect()
}

/// A filled slot: the character it holds, and whether the mask wrote it
/// itself, as a literal after a filled slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Filled {
    input: char,
    generated: bool,
}

/// What a masked input holds, slot by slot: Inputmask's `validPositions`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct MaskValue {
    slots: Vec<Option<Filled>>,
}

impl MaskValue {
    fn at(&self, position: isize) -> Option<Filled> {
        let index = usize::try_from(position).ok()?;
        let slot = self.slots.get(index)?;
        *slot
    }

    fn set(&mut self, position: isize, filled: Option<Filled>) {
        let Ok(index) = usize::try_from(position) else {
            return;
        };
        let Some(slot) = self.slots.get_mut(index) else {
            return;
        };
        *slot = filled;
    }

    /// Empties every slot from `position` on.
    fn clear_from(&mut self, position: isize) {
        let start = unsigned(position);
        let Some(tail) = self.slots.get_mut(start..) else {
            return;
        };
        tail.fill(None);
    }

    /// Inputmask's `getLastValidPosition`: the filled slot closest to
    /// `closest_to`, the last one for [`NONE`]; the literals the mask wrote
    /// count only when `strict`.
    fn last_valid(&self, closest_to: isize, strict: bool) -> isize {
        let mut before = NONE;
        let mut after = NONE;
        for (index, filled) in self.slots.iter().enumerate() {
            let Some(filled) = filled else {
                continue;
            };
            let counts = strict || !filled.generated;
            if !counts {
                continue;
            }
            let position = signed(index);
            if position <= closest_to {
                before = position;
            }
            if position >= closest_to {
                after = position;
            }
        }
        closest_of(before, after, closest_to)
    }
}

/// The closer of the last filled slot up to `closest_to` and the last one
/// from it on, the later one on a tie.
fn closest_of(before: isize, after: isize, closest_to: isize) -> isize {
    let has_no_before = before == NONE || before == closest_to;
    if has_no_before {
        return after;
    }
    if after == NONE {
        return before;
    }
    let before_gap = closest_to - before;
    let after_gap = after - closest_to;
    if before_gap < after_gap {
        return before;
    }
    after
}

/// A selection in slots, `begin` never after `end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    begin: isize,
    end: isize,
}

impl Span {
    fn at(position: isize) -> Self {
        Self {
            begin: position,
            end: position,
        }
    }

    fn of(selection: MaskSelection) -> Self {
        let begin = signed(selection.begin);
        let end = signed(selection.end);
        Self { begin, end }
    }

    fn is_selection(self) -> bool {
        self.end > self.begin
    }
}

/// How a character is placed: Inputmask's `strict` and `fromIsValid`,
/// and the character that writes a literal it is typed on.
#[derive(Clone, Copy)]
struct Placing {
    strict: bool,
    again: bool,
    skip: Option<char>,
}

impl Placing {
    /// A key typed.
    const TYPED: Self = Self {
        strict: false,
        again: false,
        skip: Some(SKIP_CHARACTER),
    };

    /// A character of a text read again, as a paste: Inputmask's
    /// `checkVal` turns the skip character off.
    const CHECKED: Self = Self {
        strict: false,
        again: false,
        skip: None,
    };

    /// A character placed again as the slots after a change move.
    fn again(self) -> Self {
        Self {
            strict: true,
            again: true,
            ..self
        }
    }
}

/// Where a character went, and the caret Inputmask sets when the
/// character only stepped over the literal it matched.
#[derive(Clone, Copy)]
struct Placed {
    position: isize,
    caret: Option<isize>,
}

/// Where Inputmask's `revalidateMask` starts emptying the slots: at the
/// selection, else at the slot it writes.
fn cleared_from(span: Span, position: isize) -> isize {
    if span.is_selection() {
        return span.begin;
    }
    position
}

/// The first slot whose character moves: the end of the span after a
/// write, the slot before it after a removal.
fn first_moved(writes: bool, end: isize) -> isize {
    if writes {
        return end;
    }
    end - 1
}

/// Inputmask's last step of `checkVal`, for a mask that starts with a slot
/// to type in: a literal the text typed on its slot is dropped again when
/// the slot after it is empty.
fn drop_free_literals(value: &mut MaskValue, literals: &[isize]) {
    for position in literals.iter().rev() {
        let position = *position;
        let is_first = position == 0;
        if is_first {
            return;
        }
        let is_filled = value.at(position).is_some();
        let is_free = value.at(position + 1).is_none();
        let drops = is_filled && is_free;
        if drops {
            value.set(position, None);
        }
    }
}

/// The last filled slot before `position`, else the first slot.
fn filled_before(value: &MaskValue, position: isize) -> isize {
    let mut index = position - 1;
    while index > 0 && value.at(index).is_none() {
        index -= 1;
    }
    index
}

fn common_prefix(before: &[char], after: &[char]) -> usize {
    let pairs = before.iter().zip(after);
    let mut count = 0;
    for (left, right) in pairs {
        if left != right {
            break;
        }
        count += 1;
    }
    count
}

/// How many characters `before` and `after` end with in common, `room` at
/// most.
fn common_suffix(before: &[char], after: &[char], room: usize) -> usize {
    let backward = before.iter().rev();
    let other_backward = after.iter().rev();
    let pairs = backward.zip(other_backward);
    let mut count = 0;
    for (left, right) in pairs {
        let is_full = count == room;
        let differs = left != right;
        let stops = is_full || differs;
        if stops {
            break;
        }
        count += 1;
    }
    count
}

/// `anchor` when Shift extends the selection, else `position`.
fn extended_from(anchor: isize, position: isize, shift: bool) -> isize {
    if shift {
        return anchor;
    }
    position
}

/// A mask: its slots and the character an empty slot shows.
#[derive(Clone, Debug, PartialEq, Eq)]
struct InputMask {
    slots: Vec<Slot>,
    placeholder: Option<char>,
}

impl InputMask {
    fn new(mask: &str, placeholder: &str) -> Self {
        let characters = mask.chars();
        let slots = characters.map(Slot::of).collect();
        let mut placeholder_characters = placeholder.chars();
        let placeholder = placeholder_characters.next();
        Self { slots, placeholder }
    }

    fn length(&self) -> isize {
        signed(self.slots.len())
    }

    fn slot(&self, position: isize) -> Option<Slot> {
        let index = usize::try_from(position).ok()?;
        self.slots.get(index).copied()
    }

    fn is_entry(&self, position: isize) -> bool {
        let slot = self.slot(position);
        slot.is_some_and(Slot::is_entry)
    }

    fn is_literal(&self, position: isize) -> bool {
        let slot = self.slot(position);
        matches!(slot, Some(Slot::Literal(_)))
    }

    fn empty(&self) -> MaskValue {
        let slots = vec![None; self.slots.len()];
        MaskValue { slots }
    }

    /// What an empty slot shows: its literal, or the placeholder.
    fn shown_empty(&self, position: isize) -> Option<char> {
        let slot = self.slot(position)?;
        match slot {
            Slot::Literal(literal) => Some(literal),
            Slot::Digit | Slot::Letter => self.placeholder,
        }
    }

    fn shown_at(&self, value: &MaskValue, position: isize) -> Option<char> {
        let filled = value.at(position);
        if let Some(filled) = filled {
            return Some(filled.input);
        }
        self.shown_empty(position)
    }

    /// The text the input shows: Inputmask's buffer.
    fn text(&self, value: &MaskValue) -> String {
        let mut text = String::new();
        for position in 0..self.length() {
            let shown = self.shown_at(value, position);
            if let Some(character) = shown {
                text.push(character);
            }
        }
        text
    }

    /// The text of the empty slots from `start` to `end`: Inputmask's
    /// buffer template.
    fn template_between(&self, start: isize, end: isize) -> String {
        let mut text = String::new();
        for position in start..end {
            let shown = self.shown_empty(position);
            if let Some(character) = shown {
                text.push(character);
            }
        }
        text
    }

    fn template(&self) -> String {
        let length = self.length();
        self.template_between(0, length)
    }

    /// Inputmask's `isMask`: a slot to type in, or, when `fuzzy`, a
    /// literal the user typed.
    fn is_mask(&self, value: &MaskValue, position: isize, fuzzy: bool) -> bool {
        let is_entry = self.is_entry(position);
        if is_entry {
            return true;
        }
        if !fuzzy {
            return false;
        }
        let filled = value.at(position);
        filled.is_some_and(|filled| !filled.generated)
    }

    /// Whether `seek_next` steps over `position`: a slot of the mask that
    /// is not one to type in.
    fn is_stepped_over(&self, value: &MaskValue, position: isize, fuzzy: bool) -> bool {
        let is_inside = self.slot(position).is_some();
        let is_mask = self.is_mask(value, position, fuzzy);
        is_inside && !is_mask
    }

    /// Inputmask's `seekNext`: the next slot to type in after `position`,
    /// or the end of the mask.
    fn seek_next(&self, value: &MaskValue, position: isize, fuzzy: bool) -> isize {
        let mut next = position + 1;
        while self.is_stepped_over(value, next, fuzzy) {
            next += 1;
        }
        next
    }

    /// Inputmask's `seekPrevious`: the slot to type in before `position`,
    /// or the first slot.
    fn seek_previous(&self, value: &MaskValue, position: isize) -> isize {
        if position <= 0 {
            return 0;
        }
        let mut previous = position - 1;
        while previous > 0 && !self.is_mask(value, previous, true) {
            previous -= 1;
        }
        previous
    }

    /// Inputmask's `newBlockMarker` set to `true`: a slot whose symbol
    /// differs from the one before it, a literal only after a slot to type
    /// in. The first slot is Inputmask's `"master"`, not `true`.
    fn starts_block(&self, position: isize) -> bool {
        let Some(slot) = self.slot(position) else {
            return false;
        };
        let Some(before) = self.slot(position - 1) else {
            return false;
        };
        let differs = before.symbol() != slot.symbol();
        let is_literal = !slot.is_entry();
        let follows_literal = !before.is_entry();
        if is_literal {
            return differs && !follows_literal;
        }
        differs
    }

    /// Whether a click past `position`, the slot after the closest filled
    /// one, goes on to the next slot: Inputmask's test in
    /// `determineNewCaretPosition`.
    fn reaches_next(&self, value: &MaskValue, position: isize) -> bool {
        let placeholder = self.shown_empty(position);
        let shown = self.shown_at(value, position);
        let has_placeholder = placeholder.is_some();
        let is_filled = shown != placeholder;
        let starts_block = self.starts_block(position);
        let holds_other = has_placeholder && is_filled && !starts_block;
        let is_mask = self.is_mask(value, position, true);
        let slot = self.slot(position);
        let symbol = slot.map(Slot::symbol);
        let shows_symbol = symbol == placeholder;
        let is_bare = !is_mask && shows_symbol;
        holds_other || is_bare
    }

    /// Inputmask's `determineNewCaretPosition` with `positionCaretOnClick`
    /// `"lvp"`: a caret goes no further than the slot after the closest
    /// filled one, and onto a slot to type in. `tabbed` collapses the
    /// selection to its end first, as the keyboard focus does. A selection
    /// stays: `None`.
    fn placed_caret(&self, value: &MaskValue, span: Span, tabbed: bool) -> Option<isize> {
        let mut begin = span.begin;
        if tabbed {
            begin = span.end;
        }
        let is_collapsed = begin == span.end;
        if !is_collapsed {
            return None;
        }
        let click = begin;
        let closest = value.last_valid(click, true);
        let mut last = self.seek_next(value, closest, true);
        if click <= last {
            let is_mask = self.is_mask(value, click, true);
            if is_mask {
                return Some(click);
            }
            let next = self.seek_next(value, click, true);
            return Some(next);
        }
        let reaches_next = self.reaches_next(value, last);
        if reaches_next {
            let next = self.seek_next(value, last, true);
            let passes_next = click >= next;
            if passes_next {
                last = next;
            }
        }
        Some(last)
    }

    /// Whether every slot to type in is filled: Inputmask's `isComplete`
    /// for a mask without optional parts.
    fn is_complete(&self, value: &MaskValue) -> bool {
        for position in 0..self.length() {
            let is_entry = self.is_entry(position);
            let is_open = value.at(position).is_none();
            let misses = is_entry && is_open;
            if misses {
                return false;
            }
        }
        true
    }

    /// Inputmask's `isValid`: places `character` at the start of `span`,
    /// else corrects it as Inputmask does. `None` leaves the value as it
    /// was.
    fn place(
        &self,
        value: &mut MaskValue,
        span: Span,
        character: char,
        placing: Placing,
    ) -> Option<Placed> {
        let saved = value.clone();
        let took = self.takes(value, span, span.begin, character, placing);
        let mut placed = None;
        if took {
            let at_start = Placed {
                position: span.begin,
                caret: None,
            };
            placed = Some(at_start);
        }
        let may_correct = !placing.strict || placing.again;
        let corrects = may_correct && !took;
        if corrects {
            placed = self.corrected(value, span, character, placing);
        }
        let Some(placed) = placed else {
            *value = saved;
            return None;
        };
        self.track_back(value, None, placed.position);
        Some(placed)
    }

    /// Inputmask's `_isValid`: whether the slot at `position` takes
    /// `character`, written there with the characters after it moved
    /// along.
    fn takes(
        &self,
        value: &mut MaskValue,
        span: Span,
        position: isize,
        character: char,
        placing: Placing,
    ) -> bool {
        let Some(slot) = self.slot(position) else {
            return false;
        };
        let accepts = slot.accepts(character);
        let is_skip = placing.skip == Some(character);
        let skips_literal = is_skip && !slot.is_entry();
        let matches = accepts || skips_literal;
        if !matches {
            return false;
        }
        let input = slot.written(character);
        let filled = Filled {
            input,
            generated: false,
        };
        let revalidated = self.revalidate(value, span, Some(filled), placing, position);
        revalidated.is_some()
    }

    /// Whether `character` is the literal already filled at `position`,
    /// or the skip character typed on it.
    fn repeats_literal(
        &self,
        value: &MaskValue,
        position: isize,
        character: char,
        placing: Placing,
    ) -> bool {
        let Some(Slot::Literal(literal)) = self.slot(position) else {
            return false;
        };
        let is_filled = value.at(position).is_some();
        let is_same = character == literal;
        let is_skip = placing.skip == Some(character);
        let matches = is_same || is_skip;
        is_filled && matches
    }

    /// Inputmask's correction of a refused character: the literal typed
    /// again on its filled slot steps the caret past it; a character
    /// refused on a literal goes to the next slot that takes it.
    fn corrected(
        &self,
        value: &mut MaskValue,
        span: Span,
        character: char,
        placing: Placing,
    ) -> Option<Placed> {
        let position = span.begin;
        let repeats = self.repeats_literal(value, position, character, placing);
        if repeats {
            let caret = self.seek_next(value, position, true);
            let stepped = Placed {
                position,
                caret: Some(caret),
            };
            return Some(stepped);
        }
        let covers = span.end > position;
        if covers {
            value.set(position, None);
        }
        let is_entry = self.is_entry(position);
        if is_entry {
            return None;
        }
        let fuzzy = position != 0;
        let last = self.seek_next(value, position, fuzzy);
        let first = position + 1;
        for next in first..=last {
            let took = self.takes(value, span, next, character, placing);
            if !took {
                continue;
            }
            self.track_back(value, Some(position), next);
            let moved = Placed {
                position: next,
                caret: None,
            };
            return Some(moved);
        }
        None
    }

    /// Inputmask's `trackbackPositions`: writes each open literal before
    /// `position` that follows a filled slot, from `from`, else from the
    /// last filled slot before `position`.
    fn track_back(&self, value: &mut MaskValue, from: Option<isize>, position: isize) {
        let start = from.unwrap_or_else(|| filled_before(value, position));
        let first = start.max(0);
        for index in first..position {
            let Some(Slot::Literal(literal)) = self.slot(index) else {
                continue;
            };
            let is_open = value.at(index).is_none();
            let follows_filled = index == 0 || value.at(index - 1).is_some();
            let fills = is_open && follows_filled;
            if fills {
                let written = Filled {
                    input: literal,
                    generated: true,
                };
                value.set(index, Some(written));
            }
        }
    }

    /// Inputmask's `revalidateMask`: writes `filled` at `position`, moving
    /// the characters already there along, or empties the span when there
    /// is nothing to write. `None` when a character finds no slot: the
    /// value is then as it was. Else, how many typed literals the removed
    /// span started with.
    fn revalidate(
        &self,
        value: &mut MaskValue,
        span: Span,
        filled: Option<Filled>,
        placing: Placing,
        position: isize,
    ) -> Option<isize> {
        let is_occupied = value.at(position).is_some();
        let has_filled = filled.is_some();
        let is_selection = span.begin != span.end;
        let reflows = is_selection || is_occupied || !has_filled;
        let moves = !placing.again && reflows;
        if moves {
            return self.reflow(value, span, filled, placing, position);
        }
        if let Some(filled) = filled {
            value.set(position, Some(filled));
        }
        Some(0)
    }

    /// The character of `saved` at `index` that moves as the span
    /// changes: one the user typed, after the span, or a literal enclosed
    /// in it.
    fn moved_at(&self, saved: &MaskValue, index: isize, span: Span) -> Option<Filled> {
        let filled = saved.at(index)?;
        if filled.generated {
            return None;
        }
        let is_after = index >= span.end;
        if is_after {
            return Some(filled);
        }
        let is_inside = index >= span.begin;
        let is_enclosed = self.is_enclosed_literal(saved, index, span);
        let moves = is_inside && is_enclosed;
        moves.then_some(filled)
    }

    /// Inputmask's `IsEnclosedStatic`: a filled literal with a filled slot
    /// on each side, a literal when that side lies in the span.
    fn is_enclosed_literal(&self, saved: &MaskValue, index: isize, span: Span) -> bool {
        let is_literal = self.is_literal(index);
        let is_filled = saved.at(index).is_some();
        let is_filled_literal = is_literal && is_filled;
        if !is_filled_literal {
            return false;
        }
        let before = index - 1;
        let after = index + 1;
        let before_inside = span.begin <= before;
        let after_inside = span.end > after;
        let has_before = self.encloses(saved, before, before_inside);
        let has_after = self.encloses(saved, after, after_inside);
        has_before && has_after
    }

    fn encloses(&self, saved: &MaskValue, position: isize, is_inside: bool) -> bool {
        let is_filled = saved.at(position).is_some();
        if !is_inside {
            return is_filled;
        }
        let is_literal = self.is_literal(position);
        is_filled && is_literal
    }

    /// The moving half of Inputmask's `revalidateMask`: empties the slots
    /// from the span on, writes `filled`, then places each character typed
    /// after it again on the first slot of its kind.
    fn reflow(
        &self,
        value: &mut MaskValue,
        span: Span,
        filled: Option<Filled>,
        placing: Placing,
        position: isize,
    ) -> Option<isize> {
        let saved = value.clone();
        let last = value.last_valid(NONE, true);
        let cleared = cleared_from(span, position);
        value.clear_from(cleared);
        let mut target = position;
        let mut next = position;
        if let Some(filled) = filled {
            value.set(position, Some(filled));
            target += 1;
            next += 1;
        }
        let is_removal = filled.is_none();
        let first = first_moved(!is_removal, span.end);
        let again = placing.again();
        let mut offset = 0;
        let mut valid = true;
        for index in first..=last {
            let moved = self.moved_at(&saved, index, span);
            if let Some(moved) = moved {
                let kind = self.slot(index);
                let mut scan = target;
                while let Some(slot) = self.slot(scan) {
                    let can_match = Some(slot) == kind;
                    if can_match {
                        let landing = Span::at(scan);
                        let placed = self.place(value, landing, moved.input, again);
                        valid = placed.is_some();
                        let landed = placed.map_or(scan, |placed| placed.position);
                        next = landed + 1;
                        if !valid {
                            break;
                        }
                    } else {
                        valid = false;
                    }
                    if valid {
                        let is_literal = self.is_literal(index);
                        let starts_span = index == span.begin;
                        let counts = is_removal && is_literal && starts_span;
                        if counts {
                            offset += 1;
                        }
                        break;
                    }
                    scan += 1;
                }
                let is_past_end = self.slot(scan).is_none();
                if is_past_end {
                    valid = false;
                }
                target = next;
            }
            if !valid {
                break;
            }
        }
        if !valid {
            *value = saved;
            return None;
        }
        Some(offset)
    }

    /// Where the caret goes after a character is placed: Inputmask's
    /// `forwardPosition`.
    fn forward_of(&self, value: &MaskValue, placed: Placed) -> isize {
        let Some(caret) = placed.caret else {
            return self.seek_next(value, placed.position, true);
        };
        caret
    }

    /// A typed character, with the caret after it, or `None` when the mask
    /// refuses it.
    fn typed(&self, value: &MaskValue, span: Span, character: char) -> Option<(MaskValue, isize)> {
        let mut typed = value.clone();
        let placed = self.place(&mut typed, span, character, Placing::TYPED)?;
        let forward = self.forward_of(&typed, placed);
        Some((typed, forward))
    }

    /// The end of what Delete takes at a caret: the slot there, or the
    /// next slot to type in after a literal.
    fn deleted_end(&self, value: &MaskValue, end: isize) -> isize {
        let is_mask = self.is_mask(value, end, true);
        if is_mask {
            return end + 1;
        }
        let next = self.seek_next(value, end, true);
        next + 1
    }

    /// Inputmask's `handleRemove`: Backspace takes the slot to type in
    /// before a caret, Delete the one at it, and the characters typed after
    /// move back.
    fn removed(&self, value: &MaskValue, span: Span, is_backward: bool) -> (MaskValue, isize) {
        let mut removed = value.clone();
        let is_collapsed = span.begin == span.end;
        let mut begin = span.begin;
        let mut end = span.end;
        if is_collapsed && is_backward {
            begin = self.seek_previous(value, begin);
        }
        if is_collapsed && !is_backward {
            end = self.deleted_end(value, end);
        }
        let target = Span { begin, end };
        let offset = self.revalidate(&mut removed, target, None, Placing::TYPED, begin);
        let Some(offset) = offset else {
            return (removed, begin);
        };
        let mut caret = begin;
        if !is_backward {
            caret += offset;
        }
        let at_caret = Span::at(caret);
        let placed = self.placed_caret(&removed, at_caret, false);
        let caret = placed.unwrap_or(caret);
        (removed, caret)
    }

    /// Whether a character refused as a text is read stands for its open
    /// slot: the placeholder, which moves the caret one slot on.
    fn skips_placeholder(&self, value: &MaskValue, index: isize, character: char) -> bool {
        let is_open = value.at(index).is_none();
        let is_entry = self.is_entry(index);
        let is_placeholder = self.placeholder == Some(character);
        is_open && is_entry && is_placeholder
    }

    fn holds_literal(&self, value: &MaskValue, position: isize) -> bool {
        let is_filled = value.at(position).is_some();
        let is_literal = self.is_literal(position);
        is_filled && is_literal
    }

    /// Inputmask's `checkVal`: `text` read from the first slot, each
    /// character typed at the caret. Inputmask also matches a run of the
    /// mask's literals in the text to mark them typed; typed on their
    /// slots here, they leave the same value.
    fn checked(&self, text: &str) -> (MaskValue, isize) {
        let mut value = self.empty();
        let mut caret = 0;
        let mut literals = Vec::new();
        for (index, character) in text.chars().enumerate() {
            let index = signed(index);
            let at_caret = Span::at(caret);
            let placed = self.place(&mut value, at_caret, character, Placing::CHECKED);
            let Some(placed) = placed else {
                let skips = self.skips_placeholder(&value, index, character);
                if skips {
                    caret += 1;
                }
                continue;
            };
            caret = self.forward_of(&value, placed);
            let holds_literal = self.holds_literal(&value, placed.position);
            if holds_literal {
                literals.push(placed.position);
                caret = placed.position + 1;
            }
        }
        drop_free_literals(&mut value, &literals);
        (value, caret)
    }

    /// Inputmask's `pasteEvent`: the text before and after the selection,
    /// unless it is the mask's own, around the pasted text, all read again
    /// from the first slot.
    fn pasted(&self, shown: &str, span: Span, pasted: &str) -> (MaskValue, isize) {
        let begin = unsigned(span.begin);
        let end = unsigned(span.end);
        let before = part_of(shown, 0, begin);
        let after = part_of(shown, end, usize::MAX);
        let length = self.length();
        let template_before = self.template_between(0, span.begin);
        let template_after = self.template_between(span.end, length);
        let keeps_before = before != template_before;
        let keeps_after = after != template_after;
        let mut combined = String::new();
        if keeps_before {
            combined.push_str(&before);
        }
        combined.push_str(pasted);
        if keeps_after {
            combined.push_str(&after);
        }
        let is_empty = combined.is_empty();
        if is_empty {
            combined = shown.to_string();
        }
        self.checked(&combined)
    }

    /// Text the keys did not bring, as Inputmask's `inputFallBackEvent`
    /// reads it against what the mask held: the characters that changed
    /// are typed again over those they replaced, or removed. `None` when
    /// the text is the mask's.
    fn changed(&self, value: &MaskValue, shown: &str) -> Option<(MaskValue, isize)> {
        let held = self.text(value);
        let is_same = held == shown;
        if is_same {
            return None;
        }
        let before: Vec<char> = held.chars().collect();
        let after: Vec<char> = shown.chars().collect();
        let prefix = common_prefix(&before, &after);
        let shortest = before.len().min(after.len());
        let room = shortest - prefix;
        let suffix = common_suffix(&before, &after, room);
        let removed_end = before.len() - suffix;
        let inserted_end = after.len() - suffix;
        let inserted = &after[prefix..inserted_end];
        let begin = signed(prefix);
        let end = signed(removed_end);
        let span = Span { begin, end };
        let is_removal = inserted.is_empty();
        if is_removal {
            let removed = self.removed(value, span, true);
            return Some(removed);
        }
        let mut changed = value.clone();
        let mut caret = begin;
        let mut target = span;
        for character in inserted {
            let typed = self.typed(&changed, target, *character);
            let Some((typed_value, forward)) = typed else {
                continue;
            };
            changed = typed_value;
            caret = forward;
            target = Span::at(forward);
        }
        Some((changed, caret))
    }
}

/// A selection in a masked input, in characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskSelection {
    pub begin: usize,
    pub end: usize,
}

impl MaskSelection {
    fn caret_at(position: isize) -> Self {
        let place = unsigned(position);
        Self {
            begin: place,
            end: place,
        }
    }
}

/// A key pressed in a masked input.
#[derive(Clone, Copy, Debug)]
pub struct MaskKeyPress<'a> {
    /// The event's `key`.
    pub key: &'a str,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    /// The text the input shows.
    pub shown: &'a str,
    pub selection: MaskSelection,
}

/// What a masked input does with an event.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaskOutcome {
    /// Whether the browser's own action is cancelled.
    pub prevents: bool,
    /// The text the input shows now.
    pub text: Option<String>,
    /// The selection to set, while the input has the focus.
    pub selection: Option<MaskSelection>,
    /// Whether an `input` event tells the page the text changed, as
    /// Inputmask triggers one after a key or a paste.
    pub notifies: bool,
}

impl MaskOutcome {
    /// The text and caret after a change the input takes over.
    fn written(text: String, caret: isize, notifies: bool) -> Self {
        let selection = MaskSelection::caret_at(caret);
        Self {
            prevents: true,
            text: Some(text),
            selection: Some(selection),
            notifies,
        }
    }

    /// A key the input takes over that changes nothing.
    fn refused() -> Self {
        Self {
            prevents: true,
            ..Self::default()
        }
    }
}

/// The character a key types, as Inputmask's `keypressEvent` reads it: a
/// key of one UTF-16 unit, without Control or Meta, unless Control and Alt
/// make AltGr.
fn typed_character(press: &MaskKeyPress<'_>) -> Option<char> {
    let units = press.key.encode_utf16().count();
    let is_ignorable = units != 1;
    if is_ignorable {
        return None;
    }
    let is_alt_graph = press.ctrl && press.alt;
    let is_command = press.ctrl || press.meta;
    let passes = is_command && !is_alt_graph;
    if passes {
        return None;
    }
    let mut characters = press.key.chars();
    characters.next()
}

/// Home or Page Up: the caret at the start, the selection from it to the
/// anchor with Shift.
fn select_start(span: Span, shift: bool) -> MaskOutcome {
    let end = extended_from(span.begin, 0, shift);
    let selection = MaskSelection {
        begin: 0,
        end: unsigned(end),
    };
    MaskOutcome {
        prevents: true,
        selection: Some(selection),
        ..MaskOutcome::default()
    }
}

/// An input under a mask, as `useMaskInput` leaves it once the mask is on:
/// the mask, what the input holds, and the text it showed when it took the
/// focus, which Escape puts back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskedInput {
    mask: InputMask,
    value: MaskValue,
    /// Inputmask's `undoValue`.
    undo: String,
}

impl MaskedInput {
    /// A mask of `9` (a number), `A` (a letter, written in capitals) and
    /// literals, whose empty slots show the first character of
    /// `placeholder`, or nothing.
    pub fn new(mask: &str, placeholder: &str) -> Self {
        let mask = InputMask::new(mask, placeholder);
        let value = mask.empty();
        let undo = String::new();
        Self { mask, value, undo }
    }

    fn shown_text(&self) -> String {
        self.mask.text(&self.value)
    }

    /// A key, as Inputmask's `keyEvent` takes it: Backspace and Delete
    /// remove, End and Page Down go after the last typed slot, Home and
    /// Page Up to the start, Escape puts back the text of the focus, and a
    /// character is typed or refused.
    pub fn key_down(&mut self, press: &MaskKeyPress<'_>) -> MaskOutcome {
        let key = press.key;
        let span = Span::of(press.selection);
        let is_removal = key == BACKSPACE || key == DELETE;
        if is_removal {
            let is_backward = key == BACKSPACE;
            return self.remove(press.shown, span, is_backward);
        }
        let is_end = key == END || key == PAGE_DOWN;
        if is_end {
            return self.select_end(span, press.shift);
        }
        let is_home = key == HOME && !press.shift;
        let is_start = is_home || key == PAGE_UP;
        if is_start {
            return select_start(span, press.shift);
        }
        let is_undo = key == ESCAPE && !press.alt;
        if is_undo {
            return self.restore();
        }
        let typed = typed_character(press);
        let Some(character) = typed else {
            return MaskOutcome::default();
        };
        self.type_character(span, character)
    }

    fn remove(&mut self, shown: &str, span: Span, is_backward: bool) -> MaskOutcome {
        let (value, caret) = self.mask.removed(&self.value, span, is_backward);
        self.value = value;
        let text = self.shown_text();
        let notifies = text != shown;
        MaskOutcome::written(text, caret, notifies)
    }

    /// End or Page Down: the caret after the last typed slot, the
    /// selection from the anchor to it with Shift.
    fn select_end(&self, span: Span, shift: bool) -> MaskOutcome {
        let last = self.value.last_valid(NONE, false);
        let caret = self.mask.seek_next(&self.value, last, true);
        let begin = extended_from(span.begin, caret, shift);
        let selection = MaskSelection {
            begin: unsigned(begin),
            end: unsigned(caret),
        };
        MaskOutcome {
            prevents: true,
            selection: Some(selection),
            ..MaskOutcome::default()
        }
    }

    /// Escape: the text of the focus read again, and the caret placed as a
    /// click would.
    fn restore(&mut self) -> MaskOutcome {
        let (value, caret) = self.mask.checked(&self.undo);
        self.value = value;
        let text = self.shown_text();
        let written = caret_in(&text, caret);
        let at_caret = Span::at(written);
        let placed = self.mask.placed_caret(&self.value, at_caret, false);
        let caret = placed.unwrap_or(written);
        let selection = MaskSelection::caret_at(caret);
        MaskOutcome {
            text: Some(text),
            selection: Some(selection),
            ..MaskOutcome::default()
        }
    }

    fn type_character(&mut self, span: Span, character: char) -> MaskOutcome {
        let typed = self.mask.typed(&self.value, span, character);
        let Some((value, caret)) = typed else {
            return MaskOutcome::refused();
        };
        self.value = value;
        let text = self.shown_text();
        MaskOutcome::written(text, caret, true)
    }

    /// A paste, as Inputmask's `pasteEvent` takes it over: what the input
    /// shows before and after the selection, unless it is the mask's own,
    /// around the pasted text, read again from the first slot.
    pub fn paste(&mut self, shown: &str, selection: MaskSelection, pasted: &str) -> MaskOutcome {
        let span = Span::of(selection);
        let (value, caret) = self.mask.pasted(shown, span, pasted);
        self.value = value;
        let text = self.shown_text();
        MaskOutcome::written(text, caret, true)
    }

    /// Text the keys did not bring, as a phone keyboard, autofill or a
    /// drop gives it: Inputmask's `inputFallBackEvent` types again what
    /// changed against what the mask held.
    pub fn input(&mut self, shown: &str) -> MaskOutcome {
        let changed = self.mask.changed(&self.value, shown);
        let Some((value, caret)) = changed else {
            return MaskOutcome::default();
        };
        self.value = value;
        let text = self.shown_text();
        let written = MaskOutcome::written(text, caret, true);
        MaskOutcome {
            prevents: false,
            ..written
        }
    }

    /// The input took the focus, as Inputmask's `focusEvent`: it shows the
    /// mask with the caret after the last typed slot and, unless the
    /// pointer is over the input, places the caret as a click would while
    /// the mask is not complete.
    pub fn focus(
        &mut self,
        shown: &str,
        selection: MaskSelection,
        is_hovered: bool,
    ) -> MaskOutcome {
        let buffer = self.shown_text();
        let mut outcome = MaskOutcome::default();
        let mut caret = Span::of(selection);
        let shows_mask = shown != buffer;
        if shows_mask {
            let last = self.value.last_valid(NONE, false);
            let next = self.mask.seek_next(&self.value, last, true);
            let written = caret_in(&buffer, next);
            caret = Span::at(written);
            outcome.selection = Some(MaskSelection::caret_at(written));
            outcome.text = Some(buffer);
        }
        let is_untouched = self.value.last_valid(NONE, false) == NONE;
        let is_complete = self.mask.is_complete(&self.value);
        let is_open = !is_complete || is_untouched;
        let places = !is_hovered && is_open;
        if places {
            let placed = self.mask.placed_caret(&self.value, caret, true);
            if let Some(placed) = placed {
                outcome.selection = Some(MaskSelection::caret_at(placed));
            }
        }
        let written_text = outcome.text.as_deref();
        let now_shown = written_text.unwrap_or(shown);
        self.undo = now_shown.to_string();
        outcome
    }

    /// A click in the focused input, as Inputmask's `clickEvent`: the
    /// caret goes no further than the slot after the closest filled one.
    pub fn click(&self, selection: MaskSelection) -> MaskOutcome {
        let span = Span::of(selection);
        let placed = self.mask.placed_caret(&self.value, span, false);
        let selection = placed.map(MaskSelection::caret_at);
        MaskOutcome {
            selection,
            ..MaskOutcome::default()
        }
    }

    /// The input lost the focus, as Inputmask's `blurEvent`: a mask nothing
    /// was typed in is cleared, so the input's own placeholder shows again.
    pub fn blur(&self, shown: &str) -> MaskOutcome {
        let is_empty = shown.is_empty();
        if is_empty {
            return MaskOutcome::default();
        }
        let template = self.mask.template();
        let is_untouched = self.value.last_valid(NONE, false) == NONE;
        let is_template = shown == template;
        let clears = is_untouched && is_template;
        let text = self.blurred_text(clears);
        MaskOutcome {
            text: Some(text),
            ..MaskOutcome::default()
        }
    }

    fn blurred_text(&self, clears: bool) -> String {
        if clears {
            return String::new();
        }
        self.shown_text()
    }
}
