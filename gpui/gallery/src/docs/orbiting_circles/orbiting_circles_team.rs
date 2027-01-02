use gpui::Role;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon, UsersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::orbiting_circles::OrbitingCircles;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MEMBERS: [&str; 5] = [
    "Amani Diallo",
    "Lea Moreau",
    "Tomas Ilunga",
    "Noor Haddad",
    "Ines Mbuyi",
];

fn toggle_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume";
    }
    "Pause"
}

fn member_of(name: &'static str) -> AnyElement {
    Avatar::new()
        .look(Look::new().size_10())
        .seed(name)
        .into_any_element()
}

pub struct OrbitingCirclesTeam {
    key: Key,
}

component!(OrbitingCirclesTeam);
ndekoui_gpui::default_new!(OrbitingCirclesTeam);

#[allow(dead_code)]
impl OrbitingCirclesTeam {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OrbitingCirclesTeam {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_paused = use_signal(window, cx, || false);
        let toggle_pause = move |_| is_paused.toggle();
        let toggle_label = toggle_label_of(is_paused());
        let members = MEMBERS.map(member_of).into_iter().collect::<Vec<_>>();

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .py_4(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .h(px(300.0))
                            .w_full()
                            .max_w_96()
                            .overflow_hidden(),
                    )
                    .role(Role::Image)
                    .aria_label("Five members of a fictional team around their workspace")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().muted)
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .top_1_2()
                                    .left_1_2()
                                    .flex()
                                    .size_12()
                                    .translate(relative(-0.5), relative(-0.5))
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_xl),
                            )
                            .child(UsersIcon::new().look(Look::new().size_5())),
                    )
                    .child(
                        OrbitingCircles::new()
                            .items(members)
                            .radius(110.0)
                            .duration(30.0)
                            .icon_size(40.0)
                            .paused(is_paused()),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(toggle_pause)
                    .when(is_paused(), |parent| parent.child(PlayIcon::new()))
                    .when(!is_paused(), |parent| parent.child(PauseIcon::new()))
                    .child(toggle_label),
            )
    }
}
