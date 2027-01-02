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
        .bg(theme().foreground.opacity(0.15))
        .p_0p5()
        .transition(Moves::COLORS, 200, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("checked", |look| look.bg(theme().primary))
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
        .bg(white())
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.2)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(0.0), black().opacity(0.04)).spread_radius(theme().hairline),
        ])
        .transition(Moves::MOVE, 300, Curve::OutQuint)
        .when_data("checked", |look| look.translate_x(relative(1.0)))
}

fn state_icon_look() -> Look {
    Look::new()
        .pointer_events_none()
        .flex()
        .h_full()
        .w_9()
        .items_center()
        .justify_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

pub struct Switch13 {
    key: Key,
}

component!(Switch13);
ndekoui_gpui::default_new!(Switch13);

#[allow(dead_code)]
impl Switch13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch13 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            state_icon_look(),
            Look::new()
                .text_color(theme().primary_foreground)
                .opacity(0.0)
                .group_data("switch", "checked", |look| look.opacity(1.0)),
        ]);
        let look_2 = cn([
            state_icon_look(),
            Look::new().text_color(theme().muted_foreground).group_data(
                "switch",
                "checked",
                |look| look.opacity(0.0),
            ),
        ]);
        SwitchRootPrimitive::new()
            .look(track_look())
            .default_checked(true)
            .aria_label("Dark mode")
            .child(SwitchThumbPrimitive::new().look(thumb_look()))
            .child(div().look(look).child(MoonIcon::new()))
            .child(div().look(look_2).child(SunIcon::new()))
    }
}
