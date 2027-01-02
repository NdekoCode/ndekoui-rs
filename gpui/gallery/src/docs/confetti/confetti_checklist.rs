use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::confetti::{ConfettiOptions, confetti};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const STEPS: [&str; 3] = [
    "Invite your team",
    "Connect a calendar",
    "Create a first project",
];

fn remaining_label_of(remaining: usize) -> String {
    match remaining {
        0 => "All set".to_string(),
        1 => "1 step left".to_string(),
        _ => format!("{remaining} steps left"),
    }
}

fn done_after(done: &[&'static str], step: &'static str, is_checked: bool) -> Vec<&'static str> {
    let others = done.iter().copied().filter(|item| *item != step);
    let mut next: Vec<&'static str> = others.collect();
    if is_checked {
        next.push(step);
    }
    next
}

fn celebrate(first_step_id: &str) {
    let origin = format!("ul:has([id=\"{first_step_id}\"])");
    confetti(ConfettiOptions {
        origin: Some(origin),
        particle_count: 80,
        spread: 80.0,
        ..ConfettiOptions::default()
    });
}

pub struct ConfettiChecklist {
    key: Key,
}

component!(ConfettiChecklist);
ndekoui_gpui::default_new!(ConfettiChecklist);

#[allow(dead_code)]
impl ConfettiChecklist {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ConfettiChecklist {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let done = use_signal(window, cx, || vec![STEPS[0]]);
        let base_id = use_id(window, cx);
        let remaining = STEPS.len() - done.read().len();
        let first_step_id = format!("{base_id}-0");
        let toggle = use_callback(
            window,
            cx,
            move |(step, is_checked): (&'static str, bool)| {
                let done = done;
                let next = done_after(&done.peek(), step, is_checked);
                let is_complete = next.len() == STEPS.len();
                let has_finished = is_checked && is_complete;
                done.set(next);
                if has_finished {
                    celebrate(&first_step_id);
                }
            },
        );

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .max_w_80()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().justify_between())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Set up your workspace"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(remaining_label_of(remaining)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_3().flex().flex_col().gap_2p5())
                    .role(Role::List)
                    .children(STEPS.into_iter().enumerate().map(|(index, step)| {
                        div()
                            .id(step)
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Checkbox::new()
                                    .id(format!("{base_id}-{index}"))
                                    .checked(done.read().contains(&step))
                                    .on_checked_change({
                                        let toggle = toggle.clone();
                                        move |checked: bool| toggle.call((step, checked))
                                    }),
                            )
                            .child(
                                Label::new()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .r#for(format!("{base_id}-{index}"))
                                    .child(step),
                            )
                    })),
            )
    }
}
