const BACKSPACE: &str = "Backspace";
const DELETE: &str = "Delete";
const END: &str = "End";
const PAGE_DOWN: &str = "PageDown";
const HOME: &str = "Home";
const PAGE_UP: &str = "PageUp";
const ESCAPE: &str = "Escape";
const SKIP_CHARACTER: char = ' ';
const NONE: isize = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Literal(char),
    Digit,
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

    fn written(self, character: char) -> char {
        match self {
            Slot::Literal(literal) => literal,
            Slot::Digit => character,
            Slot::Letter => upper_of(character),
        }
    }
}

fn is_mask_digit(character: char) -> bool {
    let is_single_unit = character.len_utf16() == 1;
    is_single_unit && character.is_numeric()
}

fn is_mask_letter(character: char) -> bool {
    let is_latin = character.is_ascii_alphabetic();
    let is_cyrillic = ('\u{410}'..='\u{44f}').contains(&character);
    let is_yo = character == '\u{401}' || character == '\u{451}';
    let is_latin_one = ('\u{c0}'..='\u{ff}').contains(&character);
    let is_micro = character == '\u{b5}';
    is_latin || is_cyrillic || is_yo || is_latin_one || is_micro
}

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

fn caret_in(text: &str, position: isize) -> isize {
    let length = text.chars().count();
    let end = signed(length);
    position.min(end)
}

fn part_of(text: &str, start: usize, count: usize) -> String {
    let characters = text.chars();
    let from_start = characters.skip(start);
    let taken = from_start.take(count);
    taken.collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Filled {
    input: char,
    generated: bool,
}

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

    fn clear_from(&mut self, position: isize) {
        let start = unsigned(position);
        let Some(tail) = self.slots.get_mut(start..) else {
            return;
        };
        tail.fill(None);
    }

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

#[derive(Clone, Copy)]
struct Placing {
    strict: bool,
    again: bool,
    skip: Option<char>,
}

impl Placing {
    const TYPED: Self = Self {
        strict: false,
        again: false,
        skip: Some(SKIP_CHARACTER),
    };

    const CHECKED: Self = Self {
        strict: false,
        again: false,
        skip: None,
    };

    fn again(self) -> Self {
        Self {
            strict: true,
            again: true,
            ..self
        }
    }
}

#[derive(Clone, Copy)]
struct Placed {
    position: isize,
    caret: Option<isize>,
}

fn cleared_from(span: Span, position: isize) -> isize {
    if span.is_selection() {
        return span.begin;
    }
    position
}

fn first_moved(writes: bool, end: isize) -> isize {
    if writes {
        return end;
    }
    end - 1
}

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

fn extended_from(anchor: isize, position: isize, shift: bool) -> isize {
    if shift {
        return anchor;
    }
    position
}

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

    fn is_stepped_over(&self, value: &MaskValue, position: isize, fuzzy: bool) -> bool {
        let is_inside = self.slot(position).is_some();
        let is_mask = self.is_mask(value, position, fuzzy);
        is_inside && !is_mask
    }

    fn seek_next(&self, value: &MaskValue, position: isize, fuzzy: bool) -> isize {
        let mut next = position + 1;
        while self.is_stepped_over(value, next, fuzzy) {
            next += 1;
        }
        next
    }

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

    fn forward_of(&self, value: &MaskValue, placed: Placed) -> isize {
        let Some(caret) = placed.caret else {
            return self.seek_next(value, placed.position, true);
        };
        caret
    }

    fn typed(&self, value: &MaskValue, span: Span, character: char) -> Option<(MaskValue, isize)> {
        let mut typed = value.clone();
        let placed = self.place(&mut typed, span, character, Placing::TYPED)?;
        let forward = self.forward_of(&typed, placed);
        Some((typed, forward))
    }

    fn deleted_end(&self, value: &MaskValue, end: isize) -> isize {
        let is_mask = self.is_mask(value, end, true);
        if is_mask {
            return end + 1;
        }
        let next = self.seek_next(value, end, true);
        next + 1
    }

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

#[derive(Clone, Copy, Debug)]
pub struct MaskKeyPress<'a> {
    pub key: &'a str,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub shown: &'a str,
    pub selection: MaskSelection,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaskOutcome {
    pub prevents: bool,
    pub text: Option<String>,
    pub selection: Option<MaskSelection>,
    pub notifies: bool,
}

impl MaskOutcome {
    fn written(text: String, caret: isize, notifies: bool) -> Self {
        let selection = MaskSelection::caret_at(caret);
        Self {
            prevents: true,
            text: Some(text),
            selection: Some(selection),
            notifies,
        }
    }

    fn refused() -> Self {
        Self {
            prevents: true,
            ..Self::default()
        }
    }
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskedInput {
    mask: InputMask,
    value: MaskValue,
    undo: String,
}

impl MaskedInput {
    pub fn new(mask: &str, placeholder: &str) -> Self {
        let mask = InputMask::new(mask, placeholder);
        let value = mask.empty();
        let undo = String::new();
        Self { mask, value, undo }
    }

    fn shown_text(&self) -> String {
        self.mask.text(&self.value)
    }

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

    pub fn paste(&mut self, shown: &str, selection: MaskSelection, pasted: &str) -> MaskOutcome {
        let span = Span::of(selection);
        let (value, caret) = self.mask.pasted(shown, span, pasted);
        self.value = value;
        let text = self.shown_text();
        MaskOutcome::written(text, caret, true)
    }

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

    pub fn click(&self, selection: MaskSelection) -> MaskOutcome {
        let span = Span::of(selection);
        let placed = self.mask.placed_caret(&self.value, span, false);
        let selection = placed.map(MaskSelection::caret_at);
        MaskOutcome {
            selection,
            ..MaskOutcome::default()
        }
    }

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
