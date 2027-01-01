//! The parts of CSS layout GPUI leaves out: `calc`, `fixed`, `order`, uneven grids.

use gpui::{
    AbsoluteLength, AlignItems, AnyElement, BorderStyle, DefiniteLength, Display, FlexDirection,
    JustifyContent, Length, Pixels, Position, SharedString, Styled, TextAlign, Window, px,
    relative,
};

use super::boxed::Boxed;
use super::env::{self, Frame, Live};
use super::grid;
use super::vars::Vars;
use super::when::When;
use super::{Body, Look};

/// `calc(share + offset)` against the parent as it was drawn last. The first draw has the share.
fn calculated((share, offset): (f32, Pixels), parent: Option<Pixels>) -> Length {
    let has_no_share = share == 0.0;
    if has_no_share {
        return offset.max(px(0.0)).into();
    }
    let known = parent.filter(|size| *size > px(0.0));
    match known {
        Some(size) => (size * share + offset).max(px(0.0)).into(),
        None => relative(share).into(),
    }
}

/// Turns what the look asks into what GPUI lays out.
pub(super) fn prepare(look: &mut Look, live: Option<&Live>, window: &Window) {
    let parent = live.map(|live| live.parent.get());
    let width = parent.map(|size| size.width);
    let height = parent.map(|size| size.height);
    let extra = &look.extra;
    let style = &mut look.style;
    if let Some(calc) = extra.calc_width {
        style.size.width = Some(calculated(calc, width));
    }
    if let Some(calc) = extra.calc_height {
        style.size.height = Some(calculated(calc, height));
    }
    if let Some(calc) = extra.calc_min_width {
        style.min_size.width = Some(calculated(calc, width));
    }
    if let Some(calc) = extra.calc_min_height {
        style.min_size.height = Some(calculated(calc, height));
    }
    if let Some(calc) = extra.calc_max_width {
        style.max_size.width = Some(calculated(calc, width));
    }
    if let Some(calc) = extra.calc_max_height {
        style.max_size.height = Some(calculated(calc, height));
    }
    if extra.is_fixed.unwrap_or(false) {
        fix_to_window(look, window);
    }
    if look.extra.is_sticky.unwrap_or(false) {
        // It keeps its place in the page: the distance only counts once it sticks.
        look.extra.stuck_top = pixels(look.style.inset.top.take(), px(0.0), window);
        look.extra.stuck_bottom = pixels(look.style.inset.bottom.take(), px(0.0), window);
        look.extra.stuck_left = pixels(look.style.inset.left.take(), px(0.0), window);
        look.extra.stuck_right = pixels(look.style.inset.right.take(), px(0.0), window);
    }
    inherit_corners(look);
    centre_between_sides(look);
    fit_to_content(look);
    let is_line = look
        .extra
        .is_inline
        .or(look.extra.is_sentence)
        .unwrap_or(false);
    if is_line {
        let own = look.style.text.text_align;
        let side = side_of_text(own.unwrap_or(window.text_style().text_align));
        look.style.justify_content.get_or_insert(side);
    }
    let is_block = look.style.display == Some(Display::Block);
    let is_free = look.style.position != Some(Position::Absolute) && !has_own_width(look);
    let takes_the_line = is_block && is_free && env::is_in_sentence();
    if takes_the_line {
        look.style.size.width = Some(relative(1.0).into());
    }
    bound_ratio(look);
    widen_dashes(look, window);
}

/// `aspect-square w-full max-w-*`: the box around it is measured before the largest width counts,
/// as high as the box is wide. The largest height that goes with it is written too.
fn bound_ratio(look: &mut Look) {
    let Some(ratio) = look.style.aspect_ratio.filter(|ratio| *ratio > 0.0) else {
        return;
    };
    let has_height = look
        .style
        .size
        .height
        .is_some_and(|height| height != Length::Auto);
    let has_largest_height = look.style.max_size.height.is_some();
    if has_height || has_largest_height {
        return;
    }
    let Some(Length::Definite(DefiniteLength::Absolute(width))) = look.style.max_size.width else {
        return;
    };
    let height = match width {
        AbsoluteLength::Pixels(width) => AbsoluteLength::Pixels(width / ratio),
        AbsoluteLength::Rems(width) => AbsoluteLength::Rems(gpui::rems(width.0 / ratio)),
    };
    look.style.max_size.height = Some(Length::Definite(DefiniteLength::Absolute(height)));
}

/// GPUI's dashes are twice as long as the line is wide: a dashed hairline looks like a plain one.
fn widen_dashes(look: &mut Look, window: &Window) {
    let is_dashed = look.style.border_style == Some(BorderStyle::Dashed);
    if !is_dashed {
        return;
    }
    let rem = window.rem_size();
    let widths = &mut look.style.border_widths;
    let sides = [
        &mut widths.top,
        &mut widths.right,
        &mut widths.bottom,
        &mut widths.left,
    ];
    for side in sides {
        let Some(width) = side else {
            continue;
        };
        let width = width.to_pixels(rem);
        let is_hairline = width > px(0.0) && width < px(1.0);
        if is_hairline {
            *side = Some(px(1.0).into());
        }
    }
}

/// `inset-x-0 mx-auto w-fit`: held by both sides, GPUI would stretch the box from one to the other.
fn centre_between_sides(look: &mut Look) {
    let is_placed = look.style.position == Some(Position::Absolute);
    let is_fitted = look.extra.fits_width.unwrap_or(false);
    let margin = &look.style.margin;
    let is_centred = margin.left == Some(Length::Auto) && margin.right == Some(Length::Auto);
    let inset = &mut look.style.inset;
    let is_held = inset.left.is_some() && inset.right.is_some();
    let is_moved = look.extra.x.is_some();
    if !is_placed || !is_fitted || !is_centred || !is_held || is_moved {
        return;
    }
    inset.right = None;
    inset.left = Some(relative(0.5).into());
    look.extra.x = Some(relative(-0.5));
    look.style.margin.left = None;
    look.style.margin.right = None;
}

/// `w-fit` and `h-fit`: a flex parent stretches its children across its direction only.
fn fit_to_content(look: &mut Look) {
    let flow = env::flow().unwrap_or_default();
    let is_flex = flow.display == Some(Display::Flex);
    let is_stretched = matches!(flow.align_items, None | Some(AlignItems::Stretch));
    if !is_flex || !is_stretched {
        return;
    }
    let direction = flow.flex_direction.unwrap_or_default();
    let is_column = matches!(
        direction,
        FlexDirection::Column | FlexDirection::ColumnReverse
    );
    let hugs = look.extra.hugs.unwrap_or(false);
    let hugs_in_cell = hugs && !has_own_width(look) && env::is_in_cell();
    let fits = if is_column {
        look.extra.fits_width.or(Some(hugs_in_cell))
    } else {
        look.extra.fits_height
    };
    if fits.unwrap_or(false) {
        look.style.align_self.get_or_insert(AlignItems::FlexStart);
    }
}

fn has_own_width(look: &Look) -> bool {
    !matches!(look.style.size.width, None | Some(Length::Auto))
}

/// Whether the box needs a row around it: a block or a grid gives its children its whole width.
pub(super) fn needs_row(look: &Look, window: &Window) -> bool {
    let is_placed = look.style.position == Some(Position::Absolute);
    if is_placed {
        return false;
    }
    let is_moved = window.text_style().text_align != TextAlign::Left;
    let is_word = look.extra.hugs.unwrap_or(false);
    let follows_text = is_moved && is_word;
    if has_own_width(look) && !follows_text {
        return false;
    }
    let flow = env::flow().unwrap_or_default();
    let is_in_block = matches!(flow.display, None | Some(Display::Block));
    let is_in_grid = flow.display == Some(Display::Grid);
    let fits = look.extra.fits_width.unwrap_or(false);
    let hugs = look.extra.hugs.unwrap_or(false);
    let shrinks_in_block = is_in_block && (fits || hugs);
    let shrinks_in_grid = is_in_grid && fits;
    shrinks_in_block || shrinks_in_grid
}

/// Where a line of text puts a box that stands in it.
pub(super) fn side_of_text(align: TextAlign) -> JustifyContent {
    match align {
        TextAlign::Left => JustifyContent::FlexStart,
        TextAlign::Center => JustifyContent::Center,
        TextAlign::Right => JustifyContent::FlexEnd,
    }
}

/// A row that aligns its first lines of text. GPUI would align the boxes by their bottoms.
pub(super) fn takes_baselines(look: &mut Look) -> bool {
    let style = &mut look.style;
    let is_asked = style.align_items == Some(AlignItems::Baseline);
    if !is_asked {
        return false;
    }
    style.align_items = Some(AlignItems::FlexStart);
    let direction = style.flex_direction.unwrap_or_default();
    matches!(direction, FlexDirection::Row | FlexDirection::RowReverse)
}

fn inherit_corners(look: &mut Look) {
    let takes_top = look.extra.inherits_top_radius.unwrap_or(false);
    let takes_all = look.extra.inherits_radius.unwrap_or(false);
    let radius = Some(super::parent_radius().into());
    let corners = &mut look.style.corner_radii;
    if takes_all || takes_top {
        corners.top_left = radius;
        corners.top_right = radius;
    }
    if takes_all {
        corners.bottom_left = radius;
        corners.bottom_right = radius;
    }
}

/// A length in pixels, a share of `whole` included.
fn pixels(length: Option<Length>, whole: Pixels, window: &Window) -> Option<Pixels> {
    let Length::Definite(length) = length? else {
        return None;
    };
    let whole = AbsoluteLength::Pixels(whole);
    Some(length.to_pixels(whole, window.rem_size()))
}

/// The size of one axis, and where it starts, when they are set against the window.
fn fixed_axis(
    whole: Pixels,
    start: Option<Pixels>,
    end: Option<Pixels>,
    size: Option<Length>,
    window: &Window,
) -> Option<Length> {
    let is_shared = matches!(size, Some(Length::Definite(DefiniteLength::Fraction(_))));
    if is_shared {
        return pixels(size, whole, window).map(Into::into);
    }
    let is_free = matches!(size, None | Some(Length::Auto));
    if !is_free {
        return size;
    }
    let (Some(start), Some(end)) = (start, end) else {
        return size;
    };
    Some((whole - start - end).max(px(0.0)).into())
}

fn fix_to_window(look: &mut Look, window: &Window) {
    let whole = window.viewport_size();
    let inset = std::mem::take(&mut look.style.inset);
    let top = pixels(inset.top, whole.height, window);
    let bottom = pixels(inset.bottom, whole.height, window);
    let left = pixels(inset.left, whole.width, window);
    let right = pixels(inset.right, whole.width, window);
    let size = &mut look.style.size;
    size.width = fixed_axis(whole.width, left, right, size.width, window);
    size.height = fixed_axis(whole.height, top, bottom, size.height, window);
    look.extra.fixed_to = Some([top, right, bottom, left]);
}

/// The `order` a child asks for at this window's width. A component keeps its own to itself.
pub(super) fn order_of(child: &mut AnyElement, frame: &Frame, window_width: f32) -> i32 {
    let Some(child) = child.downcast_mut::<Boxed>() else {
        return 0;
    };
    let look = child.written_look();
    let container_width = |name: &Option<SharedString>| {
        let width = env::container_width(Some(frame), name.as_deref());
        width.map_or(window_width, f32::from)
    };
    let mut order = look.extra.order.unwrap_or_default();
    for rule in &look.rules {
        let holds = match &rule.when {
            When::FromWidth(width) => window_width >= *width,
            When::BelowWidth(width) => window_width < *width,
            When::AtContainer(name, width) => container_width(name) >= *width,
            When::BelowContainer(name, width) => container_width(name) < *width,
            _ => false,
        };
        let Body::Look(part) = &rule.body else {
            continue;
        };
        if let (true, Some(own)) = (holds, part.extra.order) {
            order = own;
        }
    }
    order
}

/// Whether the children stand in cells made here.
pub(super) fn has_cells(look: &Look) -> bool {
    let has_tracks = |tracks: &Option<Vec<grid::Track>>| {
        tracks.as_ref().is_some_and(|tracks| !tracks.is_empty())
    };
    let is_filled = look.extra.fill_min.is_some();
    let is_uneven = has_tracks(&look.extra.columns) || has_tracks(&look.extra.lines);
    // The tracks are still there where a wider width writes `flex` over the grid.
    let is_grid = matches!(look.style.display, None | Some(Display::Grid));
    is_uneven && is_grid && !is_filled
}

/// Puts the children in the cells of a grid GPUI cannot make by itself.
pub(super) fn arrange(
    look: &mut Look,
    children: Vec<AnyElement>,
    areas: &[grid::Area],
    frame: &Frame,
    live: Option<&Live>,
    window: &Window,
) -> Vec<AnyElement> {
    if let Some(least) = look.extra.fill_min {
        let rem = window.rem_size();
        let width = live.map_or(px(0.0), |live| live.inner_width.get());
        let gap = look.style.gap.width.map_or(px(0.0), |gap| {
            gap.to_pixels(AbsoluteLength::Pixels(width), rem)
        });
        let least = least.to_pixels(rem);
        let count = grid::fitting(width.into(), least.into(), gap.into());
        let plain = std::mem::take(look);
        *look = plain.grid_cols(count);
        return children;
    }
    if !has_cells(look) {
        return children;
    }
    let columns = look.extra.columns.take().unwrap_or_default();
    let lines = look.extra.lines.take().unwrap_or_default();
    let vars = Vars::new(&look.vars, frame.parent.as_deref(), window);
    let resolved = |tracks: Vec<grid::Track>| -> Vec<grid::Track> {
        let tracks = tracks.into_iter();
        tracks.map(|track| grid::resolved(track, &vars)).collect()
    };
    let columns = resolved(columns);
    let lines = resolved(lines);
    grid::arrange(&mut look.style, &columns, &lines, children, areas)
}
