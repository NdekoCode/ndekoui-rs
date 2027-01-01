use gpui::{HitboxBehavior, MouseMoveEvent, canvas};
use ndekoui_gpui::motion::{SpringOptions, use_spring_follow};
use ndekoui_gpui::paint::RadialGradient;
use ndekoui_gpui::prelude::*;

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.0),
    ..SpringOptions::NONE
};

fn light_look(is_hovered: bool) -> Look {
    let ink = theme().foreground;
    let light = RadialGradient::new([
        (ink.opacity(0.2), 0.0),
        (ink.opacity(0.1), 0.5),
        (ink.opacity(0.05), 1.0),
    ]);
    let look = Look::new()
        .absolute()
        .rounded_full()
        .radial(light)
        .blur(px(24.0))
        .transition(Moves::OPACITY, 200, Curve::Default);
    if is_hovered {
        return look.opacity(1.0);
    }
    look.opacity(0.0)
}

/// A light that follows the pointer over the element it is put in.
pub struct Spotlight {
    key: Key,
    look: Look,
    size: f64,
    spring_options: SpringOptions,
}

component!(Spotlight);
ndekoui_gpui::default_new!(Spotlight);

impl Spotlight {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            size: 200.0,
            spring_options: FOLLOW_SPRING,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn size(mut self, size: f64) -> Self {
        self.size = size;
        self
    }

    pub fn spring_options(mut self, spring_options: SpringOptions) -> Self {
        self.spring_options = spring_options;
        self
    }
}

impl RenderOnce for Spotlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_hovered = use_signal(window, cx, || false);
        let is_still = use_prefers_reduced_motion(cx);
        let x = use_spring_follow(window, cx, 0.0, self.spring_options);
        let y = use_spring_follow(window, cx, 0.0, self.spring_options);
        let watcher = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| {
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                    if !phase.capture() {
                        return;
                    }
                    let is_over = hitbox.is_hovered(window);
                    let was_over = *is_hovered.peek();
                    if is_over != was_over {
                        is_hovered.set(is_over);
                    }
                    if !is_over {
                        return;
                    }
                    let place = event.position - bounds.origin;
                    let pointer_x = f64::from(place.x);
                    let pointer_y = f64::from(place.y);
                    if is_still {
                        x.jump(pointer_x);
                        y.jump(pointer_y);
                        return;
                    }
                    x.aim(pointer_x);
                    y.aim(pointer_y);
                });
            },
        );
        let half = self.size / 2.0;
        let left = px((x.get() - half) as f32);
        let top = px((y.get() - half) as f32);
        let light = cn([light_look(is_hovered.get()), self.look]);
        let light = light.size(px(self.size as f32)).left(left).top(top);
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .child(watcher.absolute().inset_0())
            .child(div().look(light))
    }
}
