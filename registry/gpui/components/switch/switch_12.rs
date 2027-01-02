use ndekoui_gpui::icons::{MoonIcon, SunIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

fn track_look() -> Look {
    Look::new()
        .group("switch")
        .relative()
        .grid()
        .h_8()
        .flex_shrink_0()
        .cursor_pointer()
        .grid_cols(2)
        .items_center()
        .rounded_full()
        .bg(theme().foreground.opacity(0.05))
        .p_0p5()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
}

fn thumb_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0p5()
        .bottom_0p5()
        .left_0p5()
        .w_calc(0.5, px(-2.0))
        .rounded_full()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .transition(Moves::MOVE, 300, Curve::OutQuint)
        .when_data("checked", |look| look.translate_x(relative(1.0)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn option_look() -> Look {
    Look::new()
        .pointer_events_none()
        .relative()
        .flex()
        .h_full()
        .w_9()
        .items_center()
        .justify_center()
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 200, Curve::Default)
}

pub struct Switch12 {
    key: Key,
}

component!(Switch12);
ndekoui_gpui::default_new!(Switch12);

#[allow(dead_code)]
impl Switch12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            option_look(),
            Look::new().group_data("switch", "unchecked", |look| {
                look.text_color(theme().foreground)
            }),
        ]);
        let look_2 = cn([
            option_look(),
            Look::new().group_data("switch", "checked", |look| {
                look.text_color(theme().foreground)
            }),
        ]);
        SwitchRootPrimitive::new()
            .look(track_look())
            .default_checked(true)
            .aria_label("Dark mode")
            .child(SwitchThumbPrimitive::new().look(thumb_look()))
            .child(div().look(look).child(SunIcon::new()))
            .child(div().look(look_2).child(MoonIcon::new()))
    }
}
