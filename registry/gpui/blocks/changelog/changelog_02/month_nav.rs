use gpui::{Role, ScrollHandle, ease_in_out, point};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::groups::MonthGroup;
use super::session::is_pressed_on;

const GLIDE_MS: f64 = 350.0;

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn item_look() -> Look {
    Look::new()
        .h_7()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn month_id_in(groups: &[MonthGroup], value: &str) -> Option<&'static str> {
    let group = groups.iter().find(|candidate| candidate.id == value);
    group.map(|group| group.id)
}

fn item_look_of(month_id: &str, pressed: Option<&str>) -> Look {
    let is_pressed = is_pressed_on(pressed, "month-", month_id);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([item_look(), pressed_look])
}

/// Where the strip is scrolled to when the month stands in its middle.
fn centered_offset_of(strip: &ScrollHandle, month_id: &str) -> Option<Pixels> {
    let selector = format!("[data-month-tab=\"{month_id}\"]");
    let place = page::place_of(&selector)?;
    let away = place.center().x - strip.bounds().center().x;
    let farthest = -strip.max_offset().x;
    let offset = strip.offset().x - away;
    Some(offset.clamp(farthest, px(0.0)))
}

fn glide_share_of(elapsed_ms: f64, is_still: bool) -> f32 {
    if is_still {
        return 1.0;
    }
    let share = elapsed_ms / GLIDE_MS;
    share.min(1.0) as f32
}

async fn glide(strip: ScrollHandle, redraws: Signal<u32>, target: Pixels, is_still: bool) {
    let start = strip.offset().x;
    let mut frames = Frames::start();
    while let Some(elapsed_ms) = frames.next().await {
        let share = glide_share_of(elapsed_ms, is_still);
        let eased = ease_in_out(share);
        let offset = start + (target - start) * eased;
        strip.set_offset(point(offset, px(0.0)));
        *redraws.write() += 1;
        if share >= 1.0 {
            return;
        }
    }
}

pub struct MonthNav {
    key: Key,
    groups: Vec<MonthGroup>,
    active_id: Option<String>,
    pressed: Option<&'static str>,
    on_jump: EventHandler<&'static str>,
}

component!(MonthNav);

#[allow(dead_code)]
impl MonthNav {
    #[track_caller]
    pub fn new(groups: Vec<MonthGroup>) -> Self {
        Self {
            key: Key::here(),
            groups,
            active_id: None,
            pressed: None,
            on_jump: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: impl Into<String>) -> Self {
        self.active_id = Some(active_id.into());
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_jump(mut self, on_jump: impl Fn(&'static str) + 'static) -> Self {
        self.on_jump = Callback::new(on_jump);
        self
    }
}

impl RenderOnce for MonthNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            groups,
            active_id,
            pressed,
            on_jump,
            ..
        } = self;

        let pressed_values = vec![active_id.clone().unwrap_or_default()];
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_still = should_reduce_motion();
        let strip = use_hook(window, cx, ScrollHandle::new);
        let redraws = use_signal(window, cx, || 0_u32);
        let gliding = use_hook(window, cx, || CopyValue::new(None::<Task>));
        use_reactive_effect(window, cx, (active_id,), {
            let strip = strip.clone();
            move |(active_id,)| {
                let Some(month_id) = active_id else {
                    return;
                };
                let Some(target) = centered_offset_of(&strip, &month_id) else {
                    return;
                };
                if let Some(task) = gliding.get() {
                    task.cancel();
                }
                let task = spawn(glide(strip.clone(), redraws, target, is_still));
                gliding.set(Some(task));
            }
        });
        let shown_groups = groups.clone();
        let change_month = move |next_values: Vec<String>| {
            let Some(next) = next_values.first() else {
                return;
            };
            let month_id = month_id_in(&shown_groups, next);
            if let Some(month_id) = month_id {
                on_jump.call(month_id);
            }
        };
        div()
            .look(Look::new().min_w_0())
            .role(Role::Navigation)
            .aria_label("Jump to a month")
            .child(
                div()
                    .id("months")
                    .look(
                        Look::new()
                            .relative()
                            .mx_neg_4()
                            .overflow_x_scroll()
                            .px_4()
                            .at_container(px(672.0), |look| look.mx_0().px_0()),
                    )
                    .track_scroll(&strip)
                    .child(
                        ToggleGroup::new()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.05))
                                    .rounded(theme().radius_lg)
                                    .p_0p5(),
                            )
                            .aria_label("Months")
                            .value(pressed_values)
                            .on_value_change(change_month)
                            .travel(true)
                            .size(ToggleSize::Sm)
                            .indicator_look(thumb_look())
                            .children(groups.into_iter().map(|group| {
                                ToggleGroupItem::new()
                                    .key(group.id)
                                    .look(item_look_of(group.id, pressed))
                                    .value(group.id)
                                    .child(page::name_place(format!("month-tab={}", group.id)))
                                    .child(group.label.clone())
                            })),
                    ),
            )
    }
}
