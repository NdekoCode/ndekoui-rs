//! Grids whose columns are not all the same: GPUI only has equal ones.

use std::collections::HashSet;
use std::ops::Range;

use gpui::{
    AbsoluteLength, AlignContent, AlignItems, AnyElement, Canvas, DefiniteLength, Display, Div,
    Empty, GridLocation, GridPlacement, GridTemplate, IntoElement, JustifyContent, ParentElement,
    Position, StyleRefinement, Styled, div, px, relative, rems,
};

use super::boxed::Boxed;

/// A column or a row of a grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    Fr(f32),
    Auto,
    MinContent,
    MaxContent,
    Px(f32),
    Rem(f32),
    /// `minmax(0, 20rem)`.
    UpTo(f32),
    /// `minmax(12rem, 1fr)`: rems, then the share.
    AtLeast(f32, f32),
    /// A length given by a variable.
    Var(&'static str),
}

/// A cell stretches its only child both ways, as a grid does.
fn cell(track: Track) -> Div {
    let cell = div().grid().grid_cols(1).flex_none();
    match track {
        Track::Fr(share) => {
            let mut cell = cell.min_w(px(0.0)).flex_basis(relative(0.0));
            cell.style().flex_grow = Some(share);
            cell.style().flex_shrink = Some(1.0);
            cell
        }
        Track::Px(width) => cell.w(px(width)),
        Track::Rem(width) => cell.w(rems(width)),
        Track::UpTo(width) => cell.max_w(rems(width)),
        Track::AtLeast(width, share) => {
            let mut cell = cell.min_w(rems(width)).flex_basis(relative(0.0));
            cell.style().flex_grow = Some(share);
            cell.style().flex_shrink = Some(1.0);
            cell
        }
        Track::Auto => {
            let mut cell = cell.min_w(px(0.0));
            cell.style().flex_shrink = Some(1.0);
            cell
        }
        Track::MinContent | Track::MaxContent | Track::Var(_) => cell,
    }
}

fn grows(row: Div, track: Option<&Track>) -> Div {
    let Some(track) = track else {
        return row;
    };
    let mut row = row;
    match *track {
        // Folded: what is inside is cut.
        Track::Fr(0.0) => row.h(px(0.0)).flex_none().overflow_hidden(),
        Track::Fr(share) | Track::AtLeast(_, share) => {
            row.style().flex_grow = Some(share);
            row.min_h(px(0.0))
        }
        Track::Px(height) => row.h(px(height)).flex_none(),
        Track::Rem(height) => row.h(rems(height)).flex_none(),
        _ => row.flex_none(),
    }
}

/// Where a child asks to stand in the grid.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Area {
    location: GridLocation,
    /// Out of the flow: it takes no cell.
    is_apart: bool,
}

impl Area {
    pub fn of(style: &StyleRefinement) -> Self {
        let is_placed = style.position == Some(Position::Absolute);
        let is_hidden = style.display == Some(Display::None);
        Self {
            location: style.grid_location.clone().unwrap_or_default(),
            is_apart: is_placed || is_hidden,
        }
    }

    /// What a child says before it is drawn once.
    pub fn first_guess(child: &mut AnyElement) -> Self {
        if let Some(child) = child.downcast_mut::<Boxed>() {
            return Self::of(&child.written_look().style);
        }
        let is_nothing = child.downcast_mut::<Empty>().is_some();
        let is_probe = child.downcast_mut::<Canvas<()>>().is_some();
        Self {
            location: GridLocation::default(),
            is_apart: is_nothing || is_probe,
        }
    }
}

/// The first track of a child when it asks for one, and how many it takes.
fn span_of(asked: &Range<GridPlacement>, count: usize) -> (Option<usize>, usize) {
    let line = |line: i16| {
        let from_end = count as i16 + 1 + line;
        let from_start = line - 1;
        let index = if line < 0 { from_end } else { from_start };
        index.max(0) as usize
    };
    match (asked.start, asked.end) {
        (GridPlacement::Line(start), GridPlacement::Line(end)) => {
            let (start, end) = (line(start), line(end));
            let first = start.min(end);
            (Some(first), start.abs_diff(end).max(1))
        }
        (GridPlacement::Line(start), GridPlacement::Span(span)) => {
            (Some(line(start)), span.max(1).into())
        }
        (GridPlacement::Line(start), GridPlacement::Auto) => (Some(line(start)), 1),
        (GridPlacement::Span(span), GridPlacement::Line(end)) => {
            let span = usize::from(span.max(1));
            (Some(line(end).saturating_sub(span)), span)
        }
        (GridPlacement::Auto, GridPlacement::Line(end)) => (Some(line(end).saturating_sub(1)), 1),
        (GridPlacement::Span(span), _) | (_, GridPlacement::Span(span)) => {
            (None, span.max(1).into())
        }
        (GridPlacement::Auto, GridPlacement::Auto) => (None, 1),
    }
}

/// The cells of one child.
#[derive(Clone, Copy, Default)]
struct Cells {
    row: usize,
    column: usize,
    rows: usize,
    columns: usize,
}

#[derive(Default)]
struct Taken(HashSet<(usize, usize)>);

impl Taken {
    fn is_free(&self, cells: Cells) -> bool {
        let mut rows = cells.row..cells.row + cells.rows;
        rows.all(|row| {
            let mut columns = cells.column..cells.column + cells.columns;
            columns.all(|column| !self.0.contains(&(row, column)))
        })
    }

    fn take(&mut self, cells: Cells) {
        for row in cells.row..cells.row + cells.rows {
            for column in cells.column..cells.column + cells.columns {
                self.0.insert((row, column));
            }
        }
    }
}

/// Puts each child in its cells, in the order of CSS: the ones that ask for a row go first.
fn placed(areas: &[Area], column_count: usize, line_count: usize) -> Vec<Option<Cells>> {
    let mut taken = Taken::default();
    let mut all = vec![None; areas.len()];
    let asked: Vec<_> = areas
        .iter()
        .map(|area| {
            let (column, columns) = span_of(&area.location.column, column_count);
            let (row, rows) = span_of(&area.location.row, line_count);
            let column = column.map(|column| column.min(column_count - 1));
            let room = column_count - column.unwrap_or(0);
            (row, rows, column, columns.min(room))
        })
        .collect();

    for needs_column in [true, false] {
        for (index, (row, rows, column, columns)) in asked.iter().copied().enumerate() {
            let is_turn = column.is_some() == needs_column;
            let Some(row) = row.filter(|_| is_turn) else {
                continue;
            };
            if areas[index].is_apart {
                continue;
            }
            let mut cells = Cells {
                row,
                column: column.unwrap_or(0),
                rows,
                columns,
            };
            let is_free_choice = column.is_none();
            while is_free_choice && !taken.is_free(cells) {
                cells.column += 1;
            }
            cells.column = cells.column.min(column_count - columns);
            taken.take(cells);
            all[index] = Some(cells);
        }
    }

    let (mut row, mut next) = (0, 0);
    for (index, (asked_row, rows, column, columns)) in asked.iter().copied().enumerate() {
        if areas[index].is_apart || asked_row.is_some() {
            continue;
        }
        if let Some(column) = column {
            let is_behind = column < next;
            row += usize::from(is_behind);
            next = column;
        }
        loop {
            let is_past_end = next + columns > column_count;
            if is_past_end {
                row += 1;
                next = 0;
            }
            let cells = Cells {
                row,
                column: next,
                rows,
                columns,
            };
            if taken.is_free(cells) {
                taken.take(cells);
                all[index] = Some(cells);
                next += columns;
                break;
            }
            match column {
                Some(_) => row += 1,
                None => next += 1,
            }
        }
    }
    all
}

/// Tracks GPUI's own grid can make: equal shares together, the others before and after them.
/// CSS sizes the tracks outside of a template by their content, on both sides of it.
struct Native {
    before: usize,
    shares: usize,
}

impl Native {
    fn of(tracks: &[Track]) -> Option<Self> {
        // What is left by the shares is gone: only alone does a limited track stretch.
        let is_share = |track: &Track| match track {
            Track::Fr(share) => *share > 0.0,
            Track::UpTo(_) => true,
            _ => false,
        };
        let has_other = tracks
            .iter()
            .any(|track| matches!(track, Track::AtLeast(..) | Track::Var(_) | Track::Fr(0.0)));
        if has_other {
            return None;
        }
        let first = tracks.iter().position(is_share);
        let Some(before) = first else {
            return Some(Self {
                before: 0,
                shares: 0,
            });
        };
        let rest = &tracks[before..];
        let shares = rest.iter().take_while(|track| is_share(track)).count();
        let is_equal = rest[..shares].iter().all(|track| *track == rest[0]);
        let is_together = !rest[shares..].iter().any(is_share);
        (is_equal && is_together).then_some(Self { before, shares })
    }

    /// Counted from the end of the template for the tracks that stand before it.
    fn range(&self, first: usize, span: usize) -> Range<GridPlacement> {
        let from_template = first as i16 - self.before as i16;
        let is_before = from_template < 0;
        let line = if is_before {
            from_template - self.shares as i16 - 1
        } else {
            from_template + 1
        };
        GridPlacement::Line(line)..GridPlacement::Span(span as u16)
    }

    fn template(&self) -> Option<GridTemplate> {
        let has_shares = self.shares > 0;
        has_shares.then(|| GridTemplate {
            repeat: self.shares as u16,
            ..GridTemplate::default()
        })
    }
}

fn is_measured(track: Track) -> bool {
    matches!(track, Track::Px(_) | Track::Rem(_))
}

/// The cell of a grid GPUI makes: only the width or the height of its track is its own.
fn native_cell(column: Option<Track>, line: Option<Track>) -> Div {
    let mut cell = div().grid().grid_cols(1);
    cell = match column {
        Some(Track::Px(width)) => cell.w(px(width)),
        Some(Track::Rem(width)) => cell.w(rems(width)),
        Some(Track::UpTo(width)) => cell.max_w(rems(width)),
        _ => cell,
    };
    match line {
        Some(Track::Px(height)) => cell.h(px(height)),
        Some(Track::Rem(height)) => cell.h(rems(height)),
        Some(Track::UpTo(height)) => cell.max_h(rems(height)),
        _ => cell,
    }
}

fn arrange_natively(
    style: &mut StyleRefinement,
    columns: &[Track],
    lines: &[Track],
    natives: (Native, Native),
    children: Vec<AnyElement>,
    places: &[Option<Cells>],
) -> Vec<AnyElement> {
    let (across, down) = natives;
    style.display = Some(Display::Grid);
    style.grid_cols = across.template();
    style.grid_rows = down.template();
    let has_no_share = across.shares == 0;
    let has_measured = columns.iter().any(|track| *track != Track::Auto);
    if has_no_share && has_measured {
        style.justify_content.get_or_insert(JustifyContent::Start);
    }
    // A child aligns in its cell, unless its baseline is read with the ones beside it.
    let is_baseline = style.align_items == Some(AlignItems::Baseline);
    let align = if is_baseline {
        None
    } else {
        style.align_items.take()
    };

    let mut missing: Vec<usize> = (0..columns.len()).collect();
    missing.retain(|column| is_measured(columns[*column]));
    let mut cells = Vec::with_capacity(children.len());
    for (child, place) in children.into_iter().zip(places) {
        let Some(place) = place else {
            cells.push(child);
            continue;
        };
        let has_one_column = place.columns == 1;
        let has_one_line = place.rows == 1;
        let column = has_one_column.then(|| columns.get(place.column).copied());
        let line = has_one_line.then(|| lines.get(place.row).copied());
        if has_one_column {
            missing.retain(|column| *column != place.column);
        }
        let mut cell = native_cell(column.flatten(), line.flatten());
        cell.style().align_items = align;
        cell.style().grid_location = Some(GridLocation {
            row: down.range(place.row, place.rows),
            column: across.range(place.column, place.columns),
        });
        cells.push(cell.child(child).into_any_element());
    }
    for column in missing {
        let mut strut = native_cell(Some(columns[column]), None);
        strut.style().grid_location = Some(GridLocation {
            row: down.range(0, 1),
            column: across.range(column, 1),
        });
        cells.push(strut.into_any_element());
    }
    cells
}

/// The share and the width in rems a track brings to the cell that covers it.
fn weight(track: Track) -> (f32, f32) {
    match track {
        Track::Fr(share) | Track::AtLeast(_, share) => (share, 0.0),
        Track::Rem(width) | Track::UpTo(width) => (0.0, width),
        Track::Px(width) => (0.0, width / 16.0),
        _ => (0.0, 0.0),
    }
}

fn rems_of(gap: Option<DefiniteLength>) -> f32 {
    match gap {
        Some(DefiniteLength::Absolute(AbsoluteLength::Rems(gap))) => gap.0,
        Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(gap))) => f32::from(gap) / 16.0,
        _ => 0.0,
    }
}

/// The cell of a child that takes several tracks of a row.
fn joined(tracks: &[Track], gap: f32) -> Div {
    if let [track] = tracks {
        return cell(*track);
    }
    let gaps = (tracks.len() - 1) as f32;
    let mut share = 0.0;
    let mut width = gap * gaps;
    let mut least = 0.0;
    for track in tracks {
        let (own_share, own_width) = weight(*track);
        share += own_share;
        width += own_width;
        if let Track::AtLeast(own_least, _) = track {
            least += own_least;
        }
    }
    let least = if least > 0.0 { least + width } else { 0.0 };
    let mut cell = div().grid().grid_cols(1).min_w(rems(least));
    cell = cell.flex_basis(rems(width));
    cell.style().flex_grow = Some(share);
    cell.style().flex_shrink = Some(1.0);
    cell
}

/// A column of rows, for the shares GPUI's grid cannot make.
fn arrange_in_rows(
    style: &mut StyleRefinement,
    columns: &[Track],
    lines: &[Track],
    children: Vec<AnyElement>,
    places: &[Option<Cells>],
) -> Vec<AnyElement> {
    let align = style.align_items.take();
    let justify = style.justify_content.take();
    let gap = style.gap.width;
    style.display = Some(Display::Flex);
    style.flex_direction = Some(gpui::FlexDirection::Column);
    style.grid_cols = None;
    style.grid_rows = None;

    let mut apart = Vec::new();
    let mut inside = Vec::new();
    for (child, place) in children.into_iter().zip(places) {
        match place {
            Some(place) => inside.push((*place, child)),
            None => apart.push(child),
        }
    }
    inside.sort_by_key(|(place, _)| (place.row, place.column));
    // Lines nobody sized share the room that is left.
    let is_stretched = matches!(style.align_content, None | Some(AlignContent::Stretch));
    let spreads = lines.is_empty() && is_stretched;
    let row_count = inside.last().map_or(0, |(place, _)| place.row + 1);
    let mut inside = inside.into_iter().peekable();
    let mut rows = Vec::new();
    for index in 0..row_count {
        let mut row = div().flex().flex_row().w_full();
        row.style().gap.width = gap;
        row.style().align_items = align;
        row.style().justify_content = justify;
        let mut column = 0;
        while column < columns.len() {
            let next = inside.next_if(|(place, _)| (place.row, place.column) == (index, column));
            let Some((place, child)) = next else {
                row = row.child(cell(columns[column]));
                column += 1;
                continue;
            };
            let end = column + place.columns;
            let tracks = &columns[column..end];
            let cell = joined(tracks, rems_of(gap));
            row = row.child(cell.child(child));
            column = end;
        }
        let mut row = grows(row, lines.get(index));
        if spreads {
            row.style().flex_grow = Some(1.0);
        }
        rows.push(row.into_any_element());
    }
    rows.extend(apart);
    rows
}

/// The child that stands in the first column from the first line to the last one.
fn side_of(columns: &[Track], places: &[Option<Cells>]) -> Option<usize> {
    let ends = places.iter().flatten().map(|place| place.row + place.rows);
    let line_count = ends.max().unwrap_or_default();
    let has_lines = line_count > 1 && columns.len() > 1;
    if !has_lines {
        return None;
    }
    places.iter().position(|place| {
        let Some(place) = place else {
            return false;
        };
        let is_first = place.row == 0 && place.column == 0;
        is_first && place.columns == 1 && place.rows == line_count
    })
}

/// A child along the whole height of the grid, and the rows of the others beside it.
fn arrange_beside(
    style: &mut StyleRefinement,
    columns: &[Track],
    lines: &[Track],
    children: Vec<AnyElement>,
    places: &[Option<Cells>],
    side: usize,
) -> Vec<AnyElement> {
    let mut first = cell(columns[0]);
    let mut rest = Vec::new();
    let mut rest_places = Vec::new();
    let mut apart = Vec::new();
    for (index, (child, place)) in children.into_iter().zip(places).enumerate() {
        if index == side {
            first = first.child(child);
            continue;
        }
        let Some(place) = place else {
            apart.push(child);
            continue;
        };
        rest_places.push(Some(Cells {
            column: place.column - 1,
            ..*place
        }));
        rest.push(child);
    }
    let mut inside = div().flex_1().min_w(px(0.0)).min_h(px(0.0));
    let inner = inside.style();
    inner.gap = style.gap.clone();
    inner.align_items = style.align_items.take();
    inner.justify_content = style.justify_content.take();
    let rows = arrange_in_rows(inner, &columns[1..], lines, rest, &rest_places);
    style.display = Some(Display::Flex);
    style.flex_direction = Some(gpui::FlexDirection::Row);
    style.grid_cols = None;
    style.grid_rows = None;
    let inside = inside.children(rows).into_any_element();
    let mut all = vec![first.into_any_element(), inside];
    all.extend(apart);
    all
}

/// A limited track takes all it may before the shares get anything.
fn with_limits_reached(tracks: &[Track]) -> Vec<Track> {
    let is_share = |track: &Track| matches!(track, Track::Fr(_) | Track::AtLeast(..));
    let has_shares = tracks.iter().any(is_share);
    let tracks = tracks.iter().copied();
    let reached = tracks.map(|track| match track {
        Track::UpTo(width) if has_shares => Track::Rem(width),
        track => track,
    });
    reached.collect()
}

/// Puts each child in its cell.
pub(crate) fn arrange(
    style: &mut StyleRefinement,
    columns: &[Track],
    lines: &[Track],
    children: Vec<AnyElement>,
    areas: &[Area],
) -> Vec<AnyElement> {
    let only = [Track::Fr(1.0)];
    let columns = if columns.is_empty() { &only } else { columns };
    let columns = with_limits_reached(columns);
    let columns = columns.as_slice();
    let places = placed(areas, columns.len(), lines.len());
    let natives = Native::of(columns).zip(Native::of(lines));
    match natives {
        Some(natives) => arrange_natively(style, columns, lines, natives, children, &places),
        None => match side_of(columns, &places) {
            Some(side) => arrange_beside(style, columns, lines, children, &places, side),
            None => arrange_in_rows(style, columns, lines, children, &places),
        },
    }
}

/// How many equal columns of at least `least` fit, for `repeat(auto-fill, minmax(..))`.
pub(crate) fn fitting(width: f32, least: f32, gap: f32) -> u16 {
    let count = (width + gap) / (least + gap).max(1.0);
    count.floor().max(1.0) as u16
}

pub(crate) fn resolved(track: Track, vars: &super::Vars) -> Track {
    match track {
        Track::Var(name) => match vars.length(name) {
            gpui::Length::Definite(gpui::DefiniteLength::Absolute(AbsoluteLength::Pixels(
                width,
            ))) => Track::Px(width.into()),
            gpui::Length::Definite(gpui::DefiniteLength::Absolute(AbsoluteLength::Rems(width))) => {
                Track::Rem(width.0)
            }
            gpui::Length::Definite(gpui::DefiniteLength::Fraction(share)) => Track::Fr(share),
            gpui::Length::Auto => Track::Auto,
        },
        track => track,
    }
}
