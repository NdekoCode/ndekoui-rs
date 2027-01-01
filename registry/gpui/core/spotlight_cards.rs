use gpui::{Bounds, MouseMoveEvent, Pixels, Point, canvas, point};
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_gpui::paint::{RadialGradient, transparent};
use ndekoui_gpui::prelude::*;

use crate::components::core::border_beam::Outline;
use crate::components::core::hover_cards::{link_card, link_look, surface_look};

#[allow(dead_code, reason = "an app uses only some of the tints")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpotlightTint {
    Neutral,
    #[default]
    Primary,
}

impl SpotlightTint {
    fn edge(self) -> Hsla {
        match self {
            Self::Neutral => theme().foreground.opacity(0.32),
            Self::Primary => theme().primary.opacity(0.6),
        }
    }

    fn fill(self) -> Hsla {
        match self {
            Self::Neutral => theme().foreground.opacity(0.03),
            Self::Primary => theme().primary.opacity(0.05),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct SpotlightContext {
    x: SpringValue,
    y: SpringValue,
    tint: SpotlightTint,
}

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(600.0),
    damping: Some(50.0),
    ..SpringOptions::NONE
};

const GROUP: &str = "spotlight";

const LIT: &str = "lit";

const EDGE_RADIUS: f32 = 220.0;

const FILL_RADIUS: f32 = 320.0;

/// A disc of light around a point, which fades out at `radius`.
pub(crate) fn disc_of_light(center: Point<Pixels>, radius: f32, color: Hsla) -> Look {
    let light = RadialGradient::new([(color, 0.0), (transparent(), 1.0)]).radius(0.5, 0.5);
    Look::new()
        .absolute()
        .left(center.x - px(radius))
        .top(center.y - px(radius))
        .size(px(radius * 2.0))
        .radial(light)
}

fn lit_look() -> Look {
    Look::new()
        .absolute()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::OutStrong)
        .group_data(GROUP, LIT, |look| {
            look.opacity(1.0).transition_duration(300)
        })
}

fn edge_light(center: Point<Pixels>, color: Hsla) -> impl IntoElement {
    let line = theme().hairline;
    let radius = theme().radius_xl + line;
    let light = canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let inset = line / 2.0;
            let outline = Outline::new(bounds.inset(inset), radius - inset);
            let strength = |place: Point<Pixels>| {
                let away = place - center;
                let distance = f32::from(away.x).hypot(f32::from(away.y));
                1.0 - distance / EDGE_RADIUS
            };
            outline.paint_lit(line, color, strength, window);
        },
    );
    div().look(lit_look().inset(-line)).child(light.size_full())
}

pub struct SpotlightCards {
    key: Key,
    tint: SpotlightTint,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SpotlightCards);
ndekoui_gpui::default_new!(SpotlightCards);

impl SpotlightCards {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tint: SpotlightTint::default(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn tint(mut self, tint: SpotlightTint) -> Self {
        self.tint = tint;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SpotlightCards {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SpotlightCards {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_lit = use_signal(window, cx, || false);
        let is_still = use_prefers_reduced_motion(cx);
        let x = use_spring_follow(window, cx, 0.0, FOLLOW_SPRING);
        let y = use_spring_follow(window, cx, 0.0, FOLLOW_SPRING);
        let context = SpotlightContext {
            x,
            y,
            tint: self.tint,
        };
        let follow = move |event: &MouseMoveEvent, _: &mut Window, _: &mut App| {
            let pointer_x = f64::from(event.position.x);
            let pointer_y = f64::from(event.position.y);
            let was_lit = *is_lit.peek();
            let should_glide = was_lit && !is_still;
            if should_glide {
                x.aim(pointer_x);
                y.aim(pointer_y);
                return;
            }
            x.jump(pointer_x);
            y.jump(pointer_y);
            is_lit.set(true);
        };
        let group = Look::new().grid().gap_3();
        let cards = div()
            .id("cards")
            .look(cn([group, self.look]))
            .group(GROUP)
            .data(LIT, is_lit.get())
            .on_mouse_move(follow)
            .on_hover(move |is_over, _, _| {
                if !is_over {
                    is_lit.set(false);
                }
            })
            .children(self.children);
        provide(context, cards)
    }
}

pub struct SpotlightCard {
    key: Key,
    href: Option<SharedString>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SpotlightCard);
ndekoui_gpui::default_new!(SpotlightCard);

impl SpotlightCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            href: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SpotlightCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SpotlightCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let SpotlightContext { x, y, tint } = use_context::<SpotlightContext>(window, cx);
        let focus = use_focus_handle(window, cx);
        let card = use_box(window, cx);
        let pointer = point(px(x.get() as f32), px(y.get() as f32));
        let corner = card.get().unwrap_or_default().origin;
        let disc = disc_of_light(pointer - corner, FILL_RADIUS, tint.fill());
        let fill = div()
            .look(lit_look().inset_0().overflow_hidden())
            .child(div().look(disc));
        let content = Look::new().relative().flex().flex_col().h_full();
        let look = cn([link_look(), surface_look(), self.look]);
        link_card(&focus, self.href, look)
            .child(card.probe())
            .child(fill)
            .child(edge_light(pointer, tint.edge()))
            .child(div().look(content).children(self.children))
    }
}
