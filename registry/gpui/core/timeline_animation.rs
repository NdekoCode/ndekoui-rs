use gpui::Role;
use ndekoui_gpui::frames::use_page_scroll;
use ndekoui_gpui::motion::{
    Carry, CubicBezier, InViewOptions, Reveal, ScrollContainer, Target, Transition,
    use_in_view_within, use_reveal, use_scroll_through,
};
use ndekoui_gpui::prelude::*;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SETTLE: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const SETTLE_DISTANCE: f64 = 8.0;

const SETTLE_MARGIN: &str = "0px 0px -10% 0px";

const ITEM_GROUP: &str = "item";

const SETTLING: Target = Target {
    opacity: Some(0.0),
    y: Some(SETTLE_DISTANCE),
    ..Target::NONE
};

const SETTLED: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    ..Target::NONE
};

#[derive(Clone, Copy)]
struct TimelineAnimationContext {
    container_ref: Option<ScrollContainer>,
}

fn settle_of(should_reduce_motion: bool) -> Reveal {
    if should_reduce_motion {
        return Reveal {
            hidden: SETTLED,
            visible: SETTLED,
            transition: Some(Transition::Instant),
            delay: 0.0,
            skips_movement: true,
        };
    }
    Reveal {
        hidden: SETTLING,
        visible: SETTLED,
        transition: Some(SETTLE),
        delay: 0.0,
        skips_movement: false,
    }
}

fn dot_look() -> Look {
    Look::new()
        .absolute()
        .left(px(5.0))
        .top(px(5.0))
        .size(px(6.0))
        .rounded_full()
}

pub struct TimelineAnimation {
    key: Key,
    look: Look,
    container_ref: Option<ScrollContainer>,
    children: Vec<AnyElement>,
}

component!(TimelineAnimation);
ndekoui_gpui::default_new!(TimelineAnimation);

impl TimelineAnimation {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            container_ref: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }
}

impl ParentElement for TimelineAnimation {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimelineAnimation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let context = TimelineAnimationContext {
            container_ref: self.container_ref,
        };
        let look = Look::new().flex().flex_col();
        let list = div()
            .id("timeline")
            .role(Role::List)
            .look(cn([look, self.look]))
            .children(self.children);
        provide(context, list)
    }
}

pub struct TimelineAnimationItem {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(TimelineAnimationItem);
ndekoui_gpui::default_new!(TimelineAnimationItem);

impl TimelineAnimationItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimelineAnimationItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimelineAnimationItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = try_use_context::<TimelineAnimationContext>(window, cx);
        let given = context.and_then(|context| context.container_ref);
        let container = use_page_scroll(window, cx, given);
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let options = InViewOptions {
            margin: Some(SETTLE_MARGIN),
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        let is_settled = view.is_in_view() || should_reduce_motion;
        let settle = settle_of(should_reduce_motion);
        let settled_look = use_reveal(window, cx, &settle, is_settled);
        let through = use_scroll_through(window, cx, container, ["start center", "end center"]);
        let mut progress = through.progress() as f32;
        if should_reduce_motion {
            progress = 1.0;
        }
        let is_reached = progress > 0.0;
        let line_look = Look::new()
            .absolute()
            .left(px(7.5))
            .top(px(10.0))
            .bottom(px(-10.0))
            .w(px(1.0))
            .bg(theme().border)
            .group_data(ITEM_GROUP, "last", |look| look.invisible());
        let fill_look = Look::new()
            .absolute()
            .inset_0()
            .origin(0.5, 0.0)
            .scale_y(progress)
            .bg(theme().primary);
        let line = div()
            .look(line_look)
            .child(div().look(fill_look))
            .child(through.probe());
        let ground = theme().foreground.opacity(0.15);
        let reached_look = Look::new()
            .bg(theme().primary)
            .opacity(0.0)
            .transition(Moves::OPACITY, 200, Curve::Default)
            .when_data("reached", |look| look.opacity(1.0));
        let ring_look = Look::new()
            .absolute()
            .left_0()
            .top_0p5()
            .size_4()
            .rounded_full()
            .bg(theme().muted);
        let ring = div()
            .look(ring_look)
            .child(div().look(dot_look().bg(ground)))
            .child(
                div()
                    .look(cn([dot_look(), reached_look]))
                    .data("reached", is_reached),
            );
        let look = Look::new()
            .relative()
            .pl_8()
            .pb_10()
            .last(|look| look.pb_0());
        div()
            .id("item")
            .role(Role::ListItem)
            .look(cn([look, self.look]))
            .group(ITEM_GROUP)
            .child(line)
            .child(ring)
            .child(div().look(settled_look).children(self.children))
            .carried(view)
    }
}
