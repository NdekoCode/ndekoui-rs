//! An element with its final look: where it goes, how it is painted, what it listens to.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, ContentMask, Corners, Div, Element, ElementId, Fill,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, Interactivity, IntoElement,
    JustifyContent, LayoutId, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent,
    MouseUpEvent, Overflow, Pixels, Point, Role, Size, Stateful, Styled, Window, point, px, size,
};

use super::Look;
use super::affine::Affine;
use super::env::{self, Frame, Live};
use super::layout;
use super::slot::Place;
use super::vars::{Var, VarList};
use super::wrapping::balanced;
use crate::paint::Edge;
use crate::paint::gradient::{Fade, Layer, Recipe};
use crate::paint::picture::{paint_cover, paint_image_cover, paint_recipe};
use crate::paint::shade::{self, Shape};
use crate::theme::{Theme, theme, with_theme};

const TO_BOTTOM: f32 = 180.0;
/// What GPUI cannot blur behind an element gets denser instead.
const VEIL: f32 = 0.6;

/// A child, and the foot of its first line of text.
type FootOf<'a> = (&'a Rc<Place>, Pixels);

/// GPUI's own element, told where it really is: a scale does not go through the layout.
struct Core {
    base: Stateful<Div>,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Element for Core {
    type RequestLayoutState = <Stateful<Div> as Element>::RequestLayoutState;
    type PrepaintState = <Stateful<Div> as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.base.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.base.source_location()
    }

    fn a11y_role(&self) -> Option<Role> {
        self.base.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        self.base.write_a11y_info(node);
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut gpui::A11ySubtreeBuilder,
    ) {
        self.base.a11y_synthetic_children(prepaint, builder);
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.base.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let bounds = self.bounds.get().unwrap_or(bounds);
        self.base.prepaint(id, inspector, bounds, state, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let bounds = self.bounds.get().unwrap_or(bounds);
        self.base
            .paint(id, inspector, bounds, state, hitbox, window, cx);
    }
}

/// The theme below an element whose variables change its colours.
fn recoloured(mut theme: Theme, vars: &VarList) -> Theme {
    for (name, value) in vars {
        let Var::Color(color) = *value else {
            continue;
        };
        match *name {
            "primary" => theme.primary = color,
            "ring" => theme.ring = color,
            _ => {}
        }
    }
    theme
}

pub(super) struct Placed {
    look: Look,
    frame: Rc<Frame>,
    live: Option<Rc<Live>>,
    places: Vec<Rc<Place>>,
    is_running: bool,
    has_content: bool,
    aligns_lines: bool,
    core: Option<AnyElement>,
    core_id: Option<ElementId>,
    core_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Where the scales and turns, its own included, put what is inside.
    map: Affine,
    /// Where the element is on the screen.
    bounds: Bounds<Pixels>,
    clip: Option<Bounds<Pixels>>,
    hitbox: Option<Hitbox>,
    text_color: Hsla,
    turn: isize,
}

impl Placed {
    pub fn new(
        mut look: Look,
        frame: Rc<Frame>,
        live: Option<Rc<Live>>,
        places: Vec<Rc<Place>>,
        is_running: bool,
        has_content: bool,
    ) -> Self {
        let aligns_lines = layout::takes_baselines(&mut look);
        Self {
            look,
            frame,
            live,
            places,
            is_running,
            has_content,
            aligns_lines,
            core: None,
            core_id: None,
            core_bounds: Rc::default(),
            map: Affine::SAME,
            bounds: Bounds::default(),
            clip: None,
            hitbox: None,
            text_color: Hsla::default(),
            turn: 0,
        }
    }

    pub fn request_layout(
        &mut self,
        mut base: Stateful<Div>,
        window: &mut Window,
        cx: &mut App,
    ) -> LayoutId {
        let around = window.text_style().color;
        self.text_color = self.look.style.text.color.unwrap_or(around);
        *base.style() = self.core_style();
        self.core_id = base.id();
        let core = Core {
            base,
            bounds: self.core_bounds.clone(),
        };
        let mut core = core.into_any_element();
        let radius = self.look.style.corner_radii.top_left;
        let radius = radius.map_or(px(0.0), |radius| radius.to_pixels(window.rem_size()));
        let extra = &self.look.extra;
        let is_sentence = extra.is_inline.or(extra.is_sentence).unwrap_or(false);
        let layout_id = self.inside(|| {
            env::with_radius(radius, || {
                env::with_flow(&self.look.style, || {
                    env::with_sentence(is_sentence, || {
                        env::with_peers(Some(Rc::default()), || core.request_layout(window, cx))
                    })
                })
            })
        });
        self.core = Some(core);
        self.listen_to_data(window);
        layout_id
    }

    /// What GPUI draws by itself: the layout, the text, the shadows inside and the border.
    fn core_style(&self) -> gpui::StyleRefinement {
        let mut style = (*self.look.style).clone();
        let shadows = style.box_shadow.take().unwrap_or_default();
        let mut inside = shade::inset_shadows(&shadows);
        let extra = &self.look.extra;
        let inset_width = extra.inset_ring_width.unwrap_or_default();
        if inset_width > px(0.0) {
            let color = extra.inset_ring_color.unwrap_or(self.text_color);
            inside.push(inner_line(color, inset_width));
        }
        style.box_shadow = Some(inside);
        style.background = None;
        style.opacity = None;
        // GPUI gives no focus and no key to what is hidden.
        if self.is_for_readers() {
            style.visibility = None;
        }
        style
    }

    fn is_hidden(&self) -> bool {
        self.look.style.visibility == Some(gpui::Visibility::Hidden)
    }

    fn is_for_readers(&self) -> bool {
        let is_marked = self.look.extra.is_for_readers.unwrap_or(false);
        is_marked && self.is_hidden()
    }

    fn inside<R>(&self, draw: impl FnOnce() -> R) -> R {
        let draw_below = || {
            env::with_frame(Some(self.frame.clone()), || {
                env::with_spot(None, || env::with_map(self.map, draw))
            })
        };
        let is_plain = self.frame.vars.is_empty();
        if is_plain {
            return draw_below();
        }
        with_theme(recoloured(theme(), &self.frame.vars), draw_below)
    }

    /// The names set below the element, for `has_data`.
    fn listen_to_data(&self, window: &Window) {
        let (Some(live), Some(heard)) = (&self.live, &self.frame.heard) else {
            return;
        };
        let now = heard.take();
        let has_changed = *live.heard.borrow() != now;
        if has_changed {
            live.heard.replace(now);
            window.request_animation_frame();
        }
    }

    pub fn prepaint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        self.turn = env::next_turn();
        let shift = self.shift(bounds, window);
        let flat = bounds + shift;
        self.place(flat);
        self.remember(bounds, window);
        let is_mapped = !self.map.is_same();
        let is_shifted = shift != Point::default();
        if is_mapped {
            self.scale_core(window);
        }
        if is_mapped || is_shifted {
            self.core_bounds.set(Some(self.bounds));
        }

        let content = self.content_box(flat, window);
        let scrolls = self.look.scrolls();
        let scroller = if scrolls { Some(flat) } else { env::scroller() };
        let clip = self.clip.map(|bounds| ContentMask { bounds });
        if self.aligns_lines {
            self.align_lines(window);
        }
        if self.balances_words() {
            self.balance_words(window);
        }
        let mut core = self.core.take().expect("an element is laid out first");
        let has_position = self.look.style.position.is_some();
        let positioned = has_position.then_some(flat);
        let (handle, is_told) = self.inside(|| {
            env::with_parent_box(content, || {
                env::with_positioned_box(positioned, || {
                    env::with_scroller(scroller, || {
                        env::watch_focus(|| {
                            window.with_content_mask(clip, |window| {
                                let draw = |window: &mut Window| core.prepaint(window, cx);
                                window.with_element_offset(shift, draw)
                            })
                        })
                    })
                })
            })
        });
        self.core = Some(core);
        let has_focus = handle.is_some();
        self.watch_focus(has_focus && !is_told, has_focus, window);
        self.insert_hitbox(window);
    }

    /// Drops the children of each row until their first lines of text stand on one line.
    fn align_lines(&self, window: &mut Window) {
        let mut rows: Vec<(Pixels, Vec<FootOf>)> = Vec::new();
        for place in &self.places {
            let Some(layout) = place.layout.get() else {
                continue;
            };
            let bounds = window.layout_bounds(layout);
            let is_out = place.spot.is_apart.get() || bounds.size.height <= px(0.0);
            if is_out {
                continue;
            }
            let foot = match place.line.get() {
                Some((text, baseline)) => window.layout_bounds(text).top() + baseline,
                None => bounds.bottom(),
            };
            let top = bounds.top();
            match rows.iter_mut().find(|(known, _)| *known == top) {
                Some((_, row)) => row.push((place, foot)),
                None => rows.push((top, vec![(place, foot)])),
            }
        }
        for (_, row) in rows {
            let feet = row.iter().map(|(_, foot)| *foot);
            let lowest = feet.fold(Pixels::MIN, Pixels::max);
            for (place, foot) in row {
                place.drop.set(point(px(0.0), (lowest - foot).round()));
            }
        }
    }

    fn balances_words(&self) -> bool {
        let extra = &self.look.extra;
        let is_sentence = extra.is_sentence.unwrap_or(false);
        let is_balanced = extra.is_balanced.unwrap_or(false);
        is_sentence && is_balanced
    }

    /// Moves the words of a sentence that wraps, for about the same length on each line.
    fn balance_words(&self, window: &mut Window) {
        let mut words: Vec<(&Rc<Place>, Bounds<Pixels>)> = Vec::new();
        for place in &self.places {
            let Some(layout) = place.layout.get() else {
                continue;
            };
            let bounds = window.layout_bounds(layout);
            let is_out = place.spot.is_apart.get() || bounds.size.width <= px(0.0);
            if !is_out {
                words.push((place, bounds));
            }
        }
        let boxes: Vec<Bounds<Pixels>> = words.iter().map(|(_, bounds)| *bounds).collect();
        let share = match self.look.style.justify_content {
            Some(JustifyContent::Center) => 0.5,
            Some(JustifyContent::End | JustifyContent::FlexEnd) => 1.0,
            _ => 0.0,
        };
        let moves = balanced(&boxes, share);
        for ((place, _), moved) in words.iter().zip(moves) {
            let drop = place.drop.get();
            place.drop.set(drop + moved);
        }
    }

    /// How far from its place in the layout the element is drawn.
    fn shift(&self, bounds: Bounds<Pixels>, window: &Window) -> Point<Pixels> {
        let extra = &self.look.extra;
        let rem = window.rem_size();
        let across = extra.x.map_or(px(0.0), |x| {
            x.to_pixels(AbsoluteLength::Pixels(bounds.size.width), rem)
        });
        let down = extra.y.map_or(px(0.0), |y| {
            y.to_pixels(AbsoluteLength::Pixels(bounds.size.height), rem)
        });
        let x = across + extra.x_offset.unwrap_or_default();
        let y = down + extra.y_offset.unwrap_or_default();
        let mut shift = point(x, y);
        if let Some(edges) = extra.fixed_to {
            shift += fixed_shift(edges, bounds, window.viewport_size());
        }
        if extra.is_sticky.unwrap_or(false) {
            shift += point(self.stuck_across(bounds), self.stuck_shift(bounds));
        }
        shift
    }

    /// Keeps the element in sight in its scroll box, and inside its parent.
    fn stuck_shift(&self, bounds: Bounds<Pixels>) -> Pixels {
        let Some(scroller) = env::scroller() else {
            return px(0.0);
        };
        let parent = env::parent_box();
        if let Some(top) = self.look.extra.stuck_top {
            let missing = scroller.top() + top - bounds.top();
            let room = (parent.bottom() - bounds.bottom()).max(px(0.0));
            return missing.max(px(0.0)).min(room);
        }
        if let Some(bottom) = self.look.extra.stuck_bottom {
            let missing = bounds.bottom() + bottom - scroller.bottom();
            let room = (bounds.top() - parent.top()).max(px(0.0));
            return -missing.max(px(0.0)).min(room);
        }
        px(0.0)
    }

    /// The same from left to right, for the column a table keeps in sight.
    fn stuck_across(&self, bounds: Bounds<Pixels>) -> Pixels {
        let Some(scroller) = env::scroller() else {
            return px(0.0);
        };
        let parent = env::parent_box();
        if let Some(left) = self.look.extra.stuck_left {
            let missing = scroller.left() + left - bounds.left();
            let room = (parent.right() - bounds.right()).max(px(0.0));
            return missing.max(px(0.0)).min(room);
        }
        if let Some(right) = self.look.extra.stuck_right {
            let missing = bounds.right() + right - scroller.right();
            let room = (bounds.left() - parent.left()).max(px(0.0));
            return -missing.max(px(0.0)).min(room);
        }
        px(0.0)
    }

    fn place(&mut self, flat: Bounds<Pixels>) {
        let extra = &self.look.extra;
        let scale = size(extra.scale_x.unwrap_or(1.0), extra.scale_y.unwrap_or(1.0));
        let degrees = extra.rotate.unwrap_or_default();
        let is_straight = degrees == 0.0 && scale == size(1.0, 1.0);
        self.map = env::map();
        if !is_straight {
            let (across, down) = extra.origin.unwrap_or((0.5, 0.5));
            let origin = point(
                flat.left() + flat.size.width * across,
                flat.top() + flat.size.height * down,
            );
            self.map = self.map.after(Affine::around(origin, scale, degrees));
        }
        self.bounds = self.map.upright(flat);
        self.clip = extra.clip.and_then(|clip| clipped(self.bounds, clip));
    }

    /// Lines and corners follow the scale; GPUI's element only knows its final box.
    fn scale_core(&mut self, window: &Window) {
        let rem = window.rem_size();
        let factor = self.map.scale();
        let factor = factor.width.min(factor.height);
        let is_turned = self.map.is_turned();
        let mut style = self.core_style();
        let grown = |length: AbsoluteLength| AbsoluteLength::Pixels(length.to_pixels(rem) * factor);
        let corners = &mut style.corner_radii;
        corners.top_left = corners.top_left.map(grown);
        corners.top_right = corners.top_right.map(grown);
        corners.bottom_right = corners.bottom_right.map(grown);
        corners.bottom_left = corners.bottom_left.map(grown);
        let widths = &mut style.border_widths;
        widths.top = widths.top.map(grown);
        widths.right = widths.right.map(grown);
        widths.bottom = widths.bottom.map(grown);
        widths.left = widths.left.map(grown);
        if is_turned {
            style.box_shadow = None;
            style.border_color = Some(gpui::transparent_black());
            // GPUI only cuts upright: the end of a turned text would be lost.
            style.overflow = Default::default();
        }
        let core = self.core.as_mut();
        if let Some(core) = core.and_then(|core| core.downcast_mut::<Core>()) {
            *core.base.style() = style;
        }
    }

    fn content_box(&self, flat: Bounds<Pixels>, window: &Window) -> Bounds<Pixels> {
        let rem = window.rem_size();
        let whole = flat.size.map(AbsoluteLength::Pixels);
        let padding = &self.look.style.padding;
        let border = &self.look.style.border_widths;
        let side = |padding: Option<gpui::DefiniteLength>, border: Option<AbsoluteLength>| {
            let padding = padding.map_or(px(0.0), |room| room.to_pixels(whole.width, rem));
            let border = border.map_or(px(0.0), |width| width.to_pixels(rem));
            padding + border
        };
        let left = side(padding.left, border.left);
        let right = side(padding.right, border.right);
        let top = side(padding.top, border.top);
        let bottom = side(padding.bottom, border.bottom);
        Bounds::from_corners(
            flat.origin + point(left, top),
            flat.bottom_right() - point(right, bottom),
        )
    }

    /// Sizes the next draw starts from. A new one asks for that draw when it matters.
    fn remember(&self, bounds: Bounds<Pixels>, window: &Window) {
        let Some(live) = &self.live else {
            return;
        };
        let content = self.content_box(bounds, window);
        let is_absolute = self.look.style.position == Some(gpui::Position::Absolute);
        let parent = if is_absolute {
            env::positioned_box().size
        } else {
            env::parent_box().size
        };
        let extra = &self.look.extra;
        live.size.set(bounds.size);
        let has_new_width = live.inner_width.replace(content.size.width) != content.size.width;
        let has_new_parent = live.parent.replace(parent) != parent;
        let is_container = extra.container.is_some();
        let is_filled = extra.fill_min.is_some();
        let calcs = [
            extra.calc_width,
            extra.calc_height,
            extra.calc_min_width,
            extra.calc_min_height,
            extra.calc_max_width,
            extra.calc_max_height,
        ];
        let has_calc = calcs.iter().any(Option::is_some);
        let is_container_new = is_container && has_new_width;
        let is_grid_new = is_filled && has_new_width;
        let is_calc_new = has_calc && has_new_parent;
        if is_container_new || is_grid_new || is_calc_new {
            window.request_animation_frame();
        }
    }

    fn watch_focus(&self, is_focused: bool, has_focus: bool, window: &Window) {
        let Some(live) = &self.live else {
            return;
        };
        let by_keyboard = window.last_input_was_keyboard();
        let was_focused = live.focused.replace(is_focused);
        let had_focus = live.focus_within.replace(has_focus);
        let mut has_changed = was_focused != is_focused || had_focus != has_focus;
        // A click on what the keyboard reached does not take its ring away.
        let is_new_focus = has_focus && has_changed;
        let is_typing = has_focus && by_keyboard;
        if is_new_focus || is_typing {
            let was_by_keyboard = live.by_keyboard.replace(by_keyboard);
            has_changed = has_changed || was_by_keyboard != by_keyboard;
        }
        if has_changed {
            window.request_animation_frame();
        }
    }

    fn insert_hitbox(&mut self, window: &mut Window) {
        let ignores_pointer = self.look.extra.ignores_pointer.unwrap_or(false);
        let is_deaf = self.live.is_none() || ignores_pointer;
        if is_deaf {
            return;
        }
        let bounds = self.clip.unwrap_or(self.bounds);
        self.hitbox = Some(window.insert_hitbox(bounds, HitboxBehavior::Normal));
    }

    pub fn paint(&mut self, window: &mut Window, cx: &mut App) {
        let turn = Some(self.turn);
        window.with_tab_group(turn, |window| self.paint_in_turn(window, cx));
    }

    fn paint_in_turn(&mut self, window: &mut Window, cx: &mut App) {
        self.keep_moving(window);
        self.listen_to_pointer(window);
        let style = &self.look.style;
        let is_gone = style.display == Some(gpui::Display::None);
        let is_hidden = self.is_hidden();
        let mut core = self.core.take().expect("an element is laid out first");
        if self.is_for_readers() && !is_gone {
            with_opacity(0.0, self.bounds, window, cx, |window, cx| {
                self.inside(|| core.paint(window, cx));
            });
            return;
        }
        if is_gone || is_hidden {
            self.inside(|| core.paint(window, cx));
            return;
        }
        let clip = self.clip.map(|bounds| ContentMask { bounds });
        let opacity = style.opacity.unwrap_or(1.0);
        let bounds = self.bounds;
        with_opacity(opacity, bounds, window, cx, |window, cx| {
            window.with_content_mask(clip, |window| {
                self.paint_all(&mut core, window, cx);
            });
        });
    }

    fn paint_all(&self, core: &mut AnyElement, window: &mut Window, cx: &mut App) {
        let shape = self.shape(window);
        let ground = self.ground();
        self.paint_outside(shape, ground, window);
        self.paint_ground(shape, ground, window, cx);
        self.paint_cover(shape, window, cx);
        let surface = ground.filter(|color| color.a >= 1.0);
        let surface = surface.unwrap_or_else(env::surface);
        let round = self.round(shape);
        let mut paint_inside = || {
            self.inside(|| {
                env::with_round(round, || {
                    env::with_surface(surface, || {
                        self.paint_places(window, cx, |z| z < 0);
                        core.paint(window, cx);
                        self.paint_places(window, cx, |z| z > 0);
                    });
                });
            });
        };
        let is_the_cut = self.overflow_mask().is_some();
        if is_the_cut {
            let spills = env::watch_spills(paint_inside);
            shade::paint_outer_corners(shape, spills, env::surface(), window);
            let square = |spills: bool, corner: Pixels| spills && corner <= px(0.0);
            env::pass_spills(Corners {
                top_left: square(spills.top_left, shape.corners.top_left),
                top_right: square(spills.top_right, shape.corners.top_right),
                bottom_right: square(spills.bottom_right, shape.corners.bottom_right),
                bottom_left: square(spills.bottom_left, shape.corners.bottom_left),
            });
        } else {
            paint_inside();
        }
        if shape.is_turned() {
            self.paint_turned_lines(shape, window);
        }
        let is_hatched = self.look.extra.hatch.is_some();
        if self.has_content || is_hatched {
            self.paint_veils(window);
        }
        let extra = &self.look.extra;
        if let Some(width) = extra.outline_width {
            let color = extra.outline_color.unwrap_or(self.text_color);
            let gap = extra.outline_offset.unwrap_or_default();
            let style = gpui::BorderStyle::default();
            shade::paint_band(shape, gap, width, color, style, window);
        }
    }

    fn paint_places(&self, window: &mut Window, cx: &mut App, is_wanted: fn(i32) -> bool) {
        let mut wanted: Vec<&Rc<Place>> = self
            .places
            .iter()
            .filter(|place| is_wanted(place.spot.z.get()))
            .collect();
        if wanted.is_empty() {
            return;
        }
        wanted.sort_by_key(|place| place.spot.z.get());
        let text = Some(self.look.style.text.clone());
        let paint = |window: &mut Window| {
            window.with_content_mask(self.overflow_mask(), |window| {
                window.with_text_style(text, |window| {
                    for place in wanted {
                        place.paint(window, cx);
                    }
                });
            });
        };
        // They were laid out inside GPUI's element, so their names start with its own.
        match self.core_id.clone() {
            Some(id) => window.with_id(id, paint),
            None => paint(window),
        }
    }

    /// What GPUI's element cuts its children by: the ones painted here need it too.
    fn overflow_mask(&self) -> Option<ContentMask<Pixels>> {
        let overflow = &self.look.style.overflow;
        let cuts = |side: Option<Overflow>| side.is_some_and(|side| side != Overflow::Visible);
        let is_upright = !self.map.is_turned();
        let is_cut = is_upright && (cuts(overflow.x) || cuts(overflow.y));
        is_cut.then_some(ContentMask {
            bounds: self.bounds,
        })
    }

    /// The round box what is inside is seen in: this one when it cuts, or the one above.
    fn round(&self, shape: Shape) -> Option<env::Round> {
        if self.overflow_mask().is_none() {
            return env::round();
        }
        let round = env::seen_in_round(shape.bounds, shape.corners);
        let is_upright = !shape.is_turned();
        is_upright.then_some(round)
    }

    fn corners(&self, window: &Window) -> Corners<Pixels> {
        let rem = window.rem_size();
        let factor = self.map.scale();
        let factor = factor.width.min(factor.height);
        let radii = &self.look.style.corner_radii;
        let corner = |radius: Option<AbsoluteLength>| {
            radius.map_or(px(0.0), |radius| radius.to_pixels(rem) * factor)
        };
        let corners = Corners {
            top_left: corner(radii.top_left),
            top_right: corner(radii.top_right),
            bottom_right: corner(radii.bottom_right),
            bottom_left: corner(radii.bottom_left),
        };
        corners.clamp_radii_for_quad_size(self.bounds.size)
    }

    fn shape(&self, window: &Window) -> Shape {
        let mut degrees = 0.0;
        if self.map.is_turned() {
            degrees = self.map.degrees();
        }
        Shape {
            bounds: self.bounds,
            corners: self.corners(window),
            degrees,
        }
    }

    /// The plain colour of the background, denser when it should blur what is behind.
    fn ground(&self) -> Option<Hsla> {
        let fill = self.look.style.background.as_ref().and_then(Fill::color);
        let mut color = fill.and_then(|fill| fill.as_solid())?;
        let blurs = self.look.extra.backdrop_blur.unwrap_or_default() > 0.0;
        // Under half, it is the dark of a dialog: the web shows that share of it.
        let is_veil = blurs && color.a >= 0.5;
        if is_veil {
            color.a += (1.0 - color.a) * VEIL;
        }
        Some(color)
    }

    fn paint_outside(&self, shape: Shape, ground: Option<Hsla>, window: &mut Window) {
        let has_solid_ground = ground.is_some_and(|color| color.a >= 1.0);
        let layers = self.look.extra.layers.as_deref().unwrap_or_default();
        let has_solid_layer = layers.iter().any(is_solid);
        let is_opaque = has_solid_ground || has_solid_layer;
        let is_faded = self.look.style.opacity.is_some_and(|opacity| opacity < 1.0);
        let is_see_through = !is_opaque || is_faded;
        let shadows = self.look.style.box_shadow.as_deref().unwrap_or_default();
        shade::paint_shadows(shape, shadows, is_see_through, window);

        let extra = &self.look.extra;
        let style = gpui::BorderStyle::default();
        let gap = extra.ring_offset_width.unwrap_or_default();
        if let Some(color) = extra.ring_offset_color {
            shade::paint_band(shape, px(0.0), gap, color, style, window);
        }
        let is_inside = extra.ring_inset.unwrap_or(false);
        let width = extra.ring_width.unwrap_or_default();
        if !is_inside {
            let color = extra.ring_color.unwrap_or(self.text_color);
            shade::paint_band(shape, gap, width, color, style, window);
        }
    }

    fn paint_ground(&self, shape: Shape, ground: Option<Hsla>, window: &mut Window, cx: &mut App) {
        let extra = &self.look.extra;
        let fades = self.fades(window);
        let has_text_gradient = extra.has_gradient_text.unwrap_or(false);
        let layers = extra.layers.as_deref().filter(|_| !has_text_gradient);
        let mut layers = layers.unwrap_or_default().to_vec();
        let blur = extra.blur.unwrap_or_default();
        let is_bare = !self.has_content;
        let is_blurred = is_bare && blur > 0.0;
        let is_masked = is_bare && !fades.is_empty();
        let needs_picture = is_blurred || is_masked;
        let paints_ground = ground.filter(|color| !color.is_transparent());
        if let Some(color) = paints_ground {
            let is_light = is_blurred && !is_masked && layers.is_empty();
            if is_light {
                paint_glow(shape, color, blur, window);
                return;
            }
            if needs_picture {
                layers.push(Layer::Linear(TO_BOTTOM, vec![(color, 0.0), (color, 1.0)]));
            } else {
                shade::paint_seen(shape, color.into(), window);
            }
        } else if let Some(fill) = self.look.style.background.as_ref().and_then(Fill::color) {
            shade::paint_fill(shape, fill, window);
        }
        if layers.is_empty() {
            self.paint_inner_ring(shape, window);
            return;
        }
        let has_grain = extra.grain.unwrap_or(false);
        let is_plain = !needs_picture && !has_grain;
        let gradient = shade::plain_gradient(&layers).filter(|_| is_plain);
        if let Some(gradient) = gradient {
            let seen = shape.cut();
            let is_whole = seen.bounds == shape.bounds;
            let filled = if is_whole { seen } else { shape };
            shade::paint_fill(filled, gradient, window);
            self.paint_inner_ring(shape, window);
            return;
        }
        let mut recipe = Recipe {
            layers,
            has_grain,
            opacity: 1.0,
            ..Recipe::default()
        };
        if is_bare {
            recipe.fades = fades;
            recipe.blur = blur;
        }
        paint_recipe(&recipe, shape, window, cx);
        self.paint_inner_ring(shape, window);
    }

    fn paint_cover(&self, shape: Shape, window: &mut Window, cx: &mut App) {
        let extra = &self.look.extra;
        if let Some(hatch) = extra.hatch {
            shade::paint_fill(shape.cut(), hatch, window);
        }
        if let Some(source) = &extra.picture {
            paint_cover(source, shape.bounds, shape.corners, window, cx);
        }
        if let Some(image) = &extra.image {
            paint_image_cover(image.clone(), shape.bounds, shape.corners, window);
        }
    }

    fn paint_inner_ring(&self, shape: Shape, window: &mut Window) {
        let extra = &self.look.extra;
        let is_inside = extra.ring_inset.unwrap_or(false);
        if !is_inside {
            return;
        }
        let width = extra.ring_width.unwrap_or_default();
        let color = extra.ring_color.unwrap_or(self.text_color);
        let style = gpui::BorderStyle::default();
        shade::paint_band(shape, -width, width, color, style, window);
    }

    /// GPUI cannot turn a border: it is drawn here as a line.
    fn paint_turned_lines(&self, shape: Shape, window: &mut Window) {
        let style = &self.look.style;
        let rem = window.rem_size();
        let factor = self.map.scale().width;
        let line = gpui::BorderStyle::default();
        let width = style.border_widths.top;
        if let (Some(width), Some(color)) = (width, style.border_color) {
            let width = width.to_pixels(rem) * factor;
            shade::paint_band(shape, -width, width, color, line, window);
        }
        let extra = &self.look.extra;
        if let Some(width) = extra.inset_ring_width {
            let color = extra.inset_ring_color.unwrap_or(self.text_color);
            shade::paint_band(shape, -width, width, color, line, window);
        }
    }

    /// The masks of the look, in shares of the box.
    fn fades(&self, window: &Window) -> Vec<Fade> {
        let Some(fades) = &self.look.extra.fades else {
            return Vec::new();
        };
        let rem = window.rem_size();
        let whole = self.bounds.size;
        let fades = fades.iter().map(|(side, from, to)| {
            let is_across = matches!(side, Edge::Left | Edge::Right);
            let length = if is_across { whole.width } else { whole.height };
            let share = |place: &gpui::DefiniteLength| {
                let place = place.to_pixels(AbsoluteLength::Pixels(length), rem);
                place / length.max(px(1.0))
            };
            Fade {
                side: *side,
                from: share(from),
                to: share(to),
            }
        });
        fades.collect()
    }

    fn paint_veils(&self, window: &mut Window) {
        let color = env::surface();
        let (bounds, corners) = env::seen_in_round(self.bounds, self.corners(window));
        for fade in self.fades(window) {
            let angle = match fade.side {
                Edge::Top => 180.0,
                Edge::Right => 270.0,
                Edge::Bottom => 0.0,
                Edge::Left => 90.0,
            };
            let share = (fade.from, fade.to);
            shade::paint_veil(bounds, corners, angle, color, share, window);
        }
    }

    /// Asks for the next draw while something moves, unless nobody can see it.
    fn keep_moving(&self, window: &Window) {
        if !self.is_running {
            return;
        }
        let is_endless = self.look.extra.animation.is_some();
        let seen = self.bounds.intersect(&window.content_mask().bounds);
        let is_out_of_sight = seen.is_empty() && !self.bounds.is_empty();
        let can_wait = is_endless && is_out_of_sight;
        if !can_wait {
            window.request_animation_frame();
        }
    }

    fn listen_to_pointer(&self, window: &mut Window) {
        let Some(live) = &self.live else {
            return;
        };
        let Some(hitbox) = &self.hitbox else {
            live.hovered.set(false);
            live.active.set(false);
            return;
        };
        // What is under the pointer can change without the pointer: a scroll, a new layout.
        let is_hovered = is_under_pointer(hitbox, window);
        let was_hovered = live.hovered.replace(is_hovered);
        if was_hovered != is_hovered {
            window.request_animation_frame();
        }

        let view = window.current_view();
        window.on_mouse_event({
            let live = live.clone();
            let hitbox = hitbox.clone();
            move |_: &MouseMoveEvent, phase, window, cx| {
                if !phase.capture() {
                    return;
                }
                let is_hovered = is_under_pointer(&hitbox, window);
                if live.hovered.replace(is_hovered) != is_hovered {
                    cx.notify(view);
                }
            }
        });
        window.on_mouse_event({
            let live = live.clone();
            move |_: &MouseExitEvent, phase, _, cx| {
                let was_hovered = phase.capture() && live.hovered.replace(false);
                if was_hovered {
                    cx.notify(view);
                }
            }
        });
        window.on_mouse_event({
            let live = live.clone();
            let hitbox = hitbox.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                let is_left = event.button == MouseButton::Left;
                let is_pressed = phase.capture() && is_left && hitbox.is_hovered(window);
                if is_pressed {
                    live.active.set(true);
                    cx.notify(view);
                }
            }
        });
        window.on_mouse_event({
            let live = live.clone();
            move |_: &MouseUpEvent, phase, _, cx| {
                let was_active = phase.capture() && live.active.replace(false);
                if was_active {
                    cx.notify(view);
                }
            }
        });
    }
}

fn is_solid(layer: &Layer) -> bool {
    layer.stops().iter().all(|(color, _)| color.a >= 1.0)
}

/// A finger does not hover.
fn is_under_pointer(hitbox: &Hitbox, window: &Window) -> bool {
    hitbox.is_hovered(window) && !window.last_input_was_touch()
}

fn inner_line(color: Hsla, width: Pixels) -> gpui::BoxShadow {
    gpui::BoxShadow::new(px(0.0), px(0.0), color)
        .spread_radius(width)
        .inset()
}

/// A colour with a soft edge all around: a blurred box.
fn paint_glow(shape: Shape, color: Hsla, blur: f32, window: &mut Window) {
    let shadow = gpui::BoxShadow::new(px(0.0), px(0.0), color).blur_radius(px(blur));
    window.paint_drop_shadows(shape.bounds, shape.corners, &[shadow]);
}

fn clipped(bounds: Bounds<Pixels>, clip: [f32; 4]) -> Option<Bounds<Pixels>> {
    let cuts_nothing = clip == [0.0; 4];
    if cuts_nothing {
        return None;
    }
    let [top, right, bottom, left] = clip;
    let whole = bounds.size;
    let start = bounds.origin + point(whole.width * left, whole.height * top);
    let width = whole.width * (1.0 - left - right);
    let height = whole.height * (1.0 - top - bottom);
    Some(Bounds::new(
        start,
        size(width.max(px(0.0)), height.max(px(0.0))),
    ))
}

fn fixed_shift(
    [top, right, bottom, left]: [Option<Pixels>; 4],
    bounds: Bounds<Pixels>,
    whole: Size<Pixels>,
) -> Point<Pixels> {
    let from_right = right.map(|right| whole.width - right - bounds.size.width);
    let from_bottom = bottom.map(|bottom| whole.height - bottom - bounds.size.height);
    let x = left.or(from_right).unwrap_or(bounds.left());
    let y = top.or(from_bottom).unwrap_or(bounds.top());
    point(x, y) - bounds.origin
}

/// GPUI keeps this to its own elements: an empty one lends it.
fn with_opacity(
    opacity: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
    draw: impl FnOnce(&mut Window, &mut App),
) {
    let is_solid = opacity >= 1.0;
    if is_solid {
        draw(window, cx);
        return;
    }
    let mut lender = Interactivity::new();
    lender.base_style.opacity = Some(opacity.max(0.0));
    lender.paint(None, None, bounds, None, window, cx, |_, window, cx| {
        draw(window, cx);
    });
}
