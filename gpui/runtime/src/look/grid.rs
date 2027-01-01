//! Grids whose columns are not all the same: GPUI only has equal ones.

use gpui::{
    AbsoluteLength, AnyElement, Div, IntoElement, ParentElement, StyleRefinement, Styled, div, px,
    relative, rems,
};

/// A column or a row of a grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    Fr(f32),
    Auto,
    MinContent,
    MaxContent,
    Px(f32),
    Rem(f32),
    /// `fit-content(20rem)`.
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
        Track::Fr(share) | Track::AtLeast(_, share) => {
            row.style().flex_grow = Some(share);
            row.min_h(px(0.0))
        }
        Track::Px(height) => row.h(px(height)).flex_none(),
        Track::Rem(height) => row.h(rems(height)).flex_none(),
        _ => row.flex_none(),
    }
}

/// Turns the element into a column of rows, and puts each child in its cell.
pub(crate) fn arrange(
    style: &mut StyleRefinement,
    columns: &[Track],
    lines: &[Track],
    children: Vec<AnyElement>,
) -> Vec<AnyElement> {
    let only = [Track::Fr(1.0)];
    let columns = if columns.is_empty() { &only } else { columns };
    let align = style.align_items.take();
    let justify = style.justify_content.take();
    let gap = style.gap.width;
    style.display = Some(gpui::Display::Flex);
    style.flex_direction = Some(gpui::FlexDirection::Column);
    style.grid_cols = None;
    style.grid_rows = None;

    let mut rows = Vec::new();
    let mut children = children.into_iter().peekable();
    while children.peek().is_some() {
        let mut row = div().flex().flex_row().w_full();
        row.style().gap.width = gap;
        row.style().align_items = align;
        row.style().justify_content = justify;
        for track in columns {
            row = row.child(cell(*track).children(children.next()));
        }
        let row = grows(row, lines.get(rows.len()));
        rows.push(row.into_any_element());
    }
    rows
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
