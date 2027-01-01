use gpui::{Bounds, FocusHandle, MouseMoveEvent, Pixels, Point, Role, canvas};
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::look::{Boxed, parent_radius};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, Mover, SpringOptions, SpringValue, Transition, use_moving_value,
    use_spring_follow,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::border_beam::Outline;
use crate::components::core::tilt::Lean;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverEffect {
    Zoom,
    Rise,
    Tilt,
    Trace,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HoverEffectCardImage {
    pub src: String,
    pub alt: String,
}

const CARD: &str = "card";

const TILT_DEGREES: f64 = 7.0;

const TILT_DEPTH: f64 = 900.0;

const TILT_SPRING: SpringOptions = SpringOptions::physical(260.0, 32.0, 1.0);

const CENTRE: f64 = 0.5;

const LIGHT_RADIUS: f32 = 160.0;

/// Where the light of the edge has faded out, as a share of its radius.
const LIGHT_END: f32 = 0.7;

const LIGHT_OPACITY: f32 = 0.45;

const TRACE_STROKE: f32 = 1.5;

const TRACE_IN: Transition = Transition::tween(0.5, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const TRACE_OUT: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// A card that is a link: it presses in, and shows its focus.
pub(crate) fn link_look() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .rounded(theme.radius_xl)
        .cursor_pointer()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .active(|look| look.scale(0.97))
        .focus_visible(|look| look.outline(px(2.0), theme.ring).outline_offset(px(2.0)))
}

pub(crate) fn surface_look() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .relative()
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[shade])
}

fn card_look() -> Look {
    let column = Look::new().flex().flex_col().overflow_hidden();
    cn([link_look(), surface_look(), column])
}

/// A link that takes the focus. It opens the addresses that lead out of the app.
pub(crate) fn link_card(focus: &FocusHandle, href: Option<SharedString>, look: Look) -> Boxed {
    let is_link = href.is_some();
    let address = href.filter(|href| href.contains(':'));
    div()
        .id("card")
        .role(Role::Link)
        .track_focus(&focus.clone().tab_stop(is_link))
        .look(look)
        .group(CARD)
        .when_some(address, |card, address| {
            card.on_click(move |_, _, cx| cx.open_url(&address))
        })
}

fn zooming_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_safe(|look| {
            look.group_hover(CARD, |look| look.scale(1.04).transition_duration(500))
        })
}

fn rising_look() -> Look {
    let shown = |look: Look| look.translate_y(px(0.0)).opacity(1.0);
    Look::new()
        .surface_raised()
        .absolute()
        .left_3()
        .right_3()
        .bottom_3()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_xs()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .translate_y(px(8.0))
        .opacity(0.0)
        .group_hover(CARD, move |look| shown(look).transition_duration(250))
        .group_focus_visible(CARD, shown)
}

fn card_image(image: HoverEffectCardImage, look: Look) -> impl IntoElement {
    let cover = Look::new()
        .size_full()
        .rounded_t(theme().radius_xl)
        .object_fit(ObjectFit::Cover);
    let picture = img(SharedString::from(image.src)).look(cn([cover, look]));
    div()
        .id("image")
        .role(Role::Image)
        .aria_label(image.alt)
        .size_full()
        .child(picture)
}

fn card_picture(image: Option<HoverEffectCardImage>, look: Look) -> Option<impl IntoElement> {
    let image = image?;
    let frame = Look::new()
        .relative()
        .w_full()
        .aspect_ratio(3.0 / 2.0)
        .overflow_hidden();
    Some(div().look(frame).child(card_image(image, look)))
}

struct CardWords {
    title: SharedString,
    description: Option<SharedString>,
    meta: Option<AnyElement>,
}

fn card_text(words: CardWords) -> impl IntoElement {
    let theme = theme();
    let title = Look::new()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.foreground)
        .balance();
    let description = words.description.map(|description| {
        div()
            .text_size(px(13.0))
            .text_color(theme.muted_foreground)
            .child(description)
    });
    let meta = words.meta.map(|meta| {
        let look = Look::new()
            .mt_2()
            .flex()
            .items_center()
            .gap_2()
            .text_xs()
            .text_color(theme.muted_foreground);
        div().look(look).child(meta)
    });
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .child(div().look(title).child(words.title))
        .children(description)
        .children(meta)
}

/// The light of the edge, strongest under the pointer.
fn edge_light(pointer: (f64, f64)) -> impl IntoElement {
    let radius = parent_radius();
    let line = theme().hairline;
    let color = theme().foreground.opacity(LIGHT_OPACITY);
    let light = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let across = bounds.size.width * pointer.0 as f32;
            let down = bounds.size.height * pointer.1 as f32;
            let center = bounds.origin + gpui::point(across, down);
            let inset = line / 2.0;
            let outline = Outline::new(bounds.inset(inset), radius - inset);
            let reach = LIGHT_RADIUS * LIGHT_END;
            let strength = |place: Point<Pixels>| {
                let away = place - center;
                let distance = f32::from(away.x).hypot(f32::from(away.y));
                1.0 - distance / reach
            };
            outline.paint_lit(line, color, strength, window);
        },
    );
    let look = Look::new()
        .absolute()
        .inset_0()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover(CARD, |look| look.opacity(1.0).transition_duration(200));
    div().look(look).child(light.size_full())
}

pub struct HoverEffectCard {
    key: Key,
    effect: HoverEffect,
    href: Option<SharedString>,
    title: SharedString,
    description: Option<SharedString>,
    meta: Option<AnyElement>,
    image: Option<HoverEffectCardImage>,
    look: Look,
}

component!(HoverEffectCard);
ndekoui_gpui::default_new!(HoverEffectCard);

impl HoverEffectCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            effect: HoverEffect::Zoom,
            href: None,
            title: SharedString::default(),
            description: None,
            meta: None,
            image: None,
            look: Look::new(),
        }
    }

    pub fn effect(mut self, effect: HoverEffect) -> Self {
        self.effect = effect;
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn meta(mut self, meta: impl IntoElement) -> Self {
        self.meta = Some(meta.into_any_element());
        self
    }

    pub fn image(mut self, image: HoverEffectCardImage) -> Self {
        self.image = Some(image);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for HoverEffectCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut words = CardWords {
            title: self.title,
            description: self.description,
            meta: self.meta,
        };
        let look = self.look;
        match self.effect {
            HoverEffect::Zoom => {
                let focus = use_focus_handle(window, cx);
                link_card(&focus, self.href, cn([card_look(), look]))
                    .children(card_picture(self.image, zooming_look()))
                    .child(card_text(words))
                    .into_any_element()
            }
            HoverEffect::Rise => {
                let focus = use_focus_handle(window, cx);
                let panel = words.meta.take();
                let panel = panel.map(|meta| div().look(rising_look()).child(meta));
                let image = self.image.map(|image| card_image(image, Look::new()));
                let frame = Look::new()
                    .relative()
                    .w_full()
                    .aspect_ratio(4.0 / 3.0)
                    .overflow_hidden()
                    .bg(theme().foreground.opacity(0.03));
                let frame = div().look(frame).children(image).children(panel);
                link_card(&focus, self.href, cn([card_look(), look]))
                    .child(frame)
                    .child(card_text(words))
                    .into_any_element()
            }
            HoverEffect::Tilt => TiltCard {
                key: Key::here(),
                href: self.href,
                words,
                image: self.image,
                look,
            }
            .into_any_element(),
            HoverEffect::Trace => TraceCard {
                key: Key::here(),
                href: self.href,
                words,
                image: self.image,
                look: cn([card_look(), look]),
            }
            .into_any_element(),
        }
    }
}

struct TiltCard {
    key: Key,
    href: Option<SharedString>,
    words: CardWords,
    image: Option<HoverEffectCardImage>,
    look: Look,
}

component!(TiltCard);

/// Draws the card where its lean puts it, and keeps the box that the pointer is measured in.
#[derive(Clone, Copy)]
struct Leaning {
    lean: Lean,
    place: CopyValue<Bounds<Pixels>>,
}

impl Mover for Leaning {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        self.place.set(bounds);
        self.lean.shift(bounds)
    }
}

#[derive(Clone, Copy)]
struct Pointer {
    at: Signal<(f64, f64)>,
    smooth_x: SpringValue,
    smooth_y: SpringValue,
}

impl Pointer {
    fn move_to(self, x: f64, y: f64) {
        self.at.set((x, y));
        self.smooth_x.aim(x);
        self.smooth_y.aim(y);
    }

    fn lean(self, is_still: bool) -> Lean {
        let full_turn = TILT_DEGREES * 2.0;
        let mut lean = Lean {
            rotate_x: TILT_DEGREES - full_turn * self.smooth_y.get(),
            rotate_y: full_turn * self.smooth_x.get() - TILT_DEGREES,
            depth: TILT_DEPTH,
        };
        if is_still {
            lean.rotate_x = 0.0;
            lean.rotate_y = 0.0;
        }
        lean
    }
}

impl RenderOnce for TiltCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = prefers_reduced_motion(cx);
        let focus = use_focus_handle(window, cx);
        let pointer = Pointer {
            at: use_signal(window, cx, || (CENTRE, CENTRE)),
            smooth_x: use_spring_follow(window, cx, CENTRE, TILT_SPRING),
            smooth_y: use_spring_follow(window, cx, CENTRE, TILT_SPRING),
        };
        let place = use_hook(window, cx, || CopyValue::new(Bounds::default()));
        let lean = pointer.lean(is_still);
        let surface = Look::new().flex().flex_col().size_full().overflow_hidden();
        let surface = div()
            .look(cn([surface_look(), surface, lean.look()]))
            .children(card_picture(self.image, Look::new()))
            .child(card_text(self.words))
            .child(edge_light(pointer.at.get()))
            .carried(Leaning { lean, place });
        link_card(&focus, self.href, cn([link_look(), self.look]))
            .on_mouse_move(move |event: &MouseMoveEvent, _, _| {
                let place = place.get();
                let from_corner = event.position - place.origin;
                let across = f64::from(from_corner.x / place.size.width);
                let down = f64::from(from_corner.y / place.size.height);
                pointer.move_to(across, down);
            })
            .on_hover(move |is_over, _, _| {
                if !is_over {
                    pointer.move_to(CENTRE, CENTRE);
                }
            })
            .child(surface)
    }
}

struct TraceCard {
    key: Key,
    href: Option<SharedString>,
    words: CardWords,
    image: Option<HoverEffectCardImage>,
    look: Look,
}

component!(TraceCard);

impl RenderOnce for TraceCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = use_focus_handle(window, cx);
        let is_over = use_signal(window, cx, || false);
        let is_hovered = is_over.get();
        let is_focused = focus.is_focused(window) && window.last_input_was_keyboard();
        let mut target = 0.0;
        if is_hovered || is_focused {
            target = 1.0;
        }
        let mut transition = TRACE_OUT;
        if is_hovered {
            transition = TRACE_IN;
        }
        let drawn = use_moving_value(window, cx, target, &transition, 0.0);
        let radius = theme().radius_xl;
        let color = theme().primary;
        let trace = canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                if drawn <= 0.0 {
                    return;
                }
                let width = px(TRACE_STROKE);
                let inset = width / 2.0;
                let outline = Outline::new(bounds.inset(inset), radius - inset);
                let length = outline.length() * drawn as f32;
                if let Some(line) = outline.line(0.0, length, width) {
                    window.paint_path(line, color);
                }
            },
        );
        link_card(&focus, self.href, self.look)
            .on_hover(move |is_hovered, _, _| is_over.set(*is_hovered))
            .children(card_picture(self.image, Look::new()))
            .child(card_text(self.words))
            .child(trace.absolute().inset_0())
    }
}
