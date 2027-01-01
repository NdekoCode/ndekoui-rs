//! The parts of CSS layout GPUI leaves out: `calc`, `fixed`, `order`, uneven grids.

use gpui::{
    AbsoluteLength, AnyElement, DefiniteLength, Length, Pixels, Styled, Window, px, relative,
};

use super::boxed::Boxed;
use super::env::{Frame, Live};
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
    }
    inherit_corners(look);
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
pub(super) fn order_of(child: &mut AnyElement, window_width: f32) -> i32 {
    let Some(child) = child.downcast_mut::<Boxed>() else {
        return 0;
    };
    let look = child.written_look();
    let mut order = look.extra.order.unwrap_or_default();
    for rule in &look.rules {
        let holds = match rule.when {
            When::FromWidth(width) => window_width >= width,
            When::BelowWidth(width) => window_width < width,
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

/// Puts the children in the cells of a grid GPUI cannot make by itself.
pub(super) fn arrange(
    look: &mut Look,
    children: Vec<AnyElement>,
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
    let columns = look.extra.columns.take().unwrap_or_default();
    let lines = look.extra.lines.take().unwrap_or_default();
    let is_even = columns.is_empty() && lines.is_empty();
    if is_even {
        return children;
    }
    let vars = Vars::new(&look.vars, frame.parent.as_deref(), window);
    let resolved = |tracks: Vec<grid::Track>| -> Vec<grid::Track> {
        let tracks = tracks.into_iter();
        tracks.map(|track| grid::resolved(track, &vars)).collect()
    };
    let columns = resolved(columns);
    let lines = resolved(lines);
    grid::arrange(&mut look.style, &columns, &lines, children)
}
