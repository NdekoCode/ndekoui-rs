pub mod data;
pub mod member_bio;
pub mod member_card;
pub mod opening_card;

use gpui::Role;
use ndekoui_gpui::icons::UsersIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};

use self::data::{MEMBERS, SECTION};
use self::member_card::MemberCard;
use self::opening_card::OpeningCard;

const SHOWN_ID: &str = "mei";

type OpenIds = Option<Vec<&'static str>>;

fn open_ids_of(state: &OpenIds, should_reduce_motion: bool) -> Vec<&'static str> {
    if let Some(ids) = state {
        return ids.clone();
    }
    if should_reduce_motion {
        return vec![SHOWN_ID];
    }
    Vec::new()
}

fn with_toggled(ids: &[&'static str], id: &'static str, is_open: bool) -> Vec<&'static str> {
    let others = ids.iter().filter(|candidate| **candidate != id);
    let mut others: Vec<&'static str> = others.copied().collect();
    if is_open {
        others.push(id);
    }
    others
}

pub struct TeamSections01 {
    key: Key,
}

component!(TeamSections01);
ndekoui_gpui::default_new!(TeamSections01);

#[allow(dead_code)]
impl TeamSections01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TeamSections01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || None::<Vec<&'static str>>);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let open_ids = use_memo(window, cx, {
            let state = state.clone();
            move || {
                let is_still = should_reduce_motion();
                state.with(|state| open_ids_of(state, is_still))
            }
        });
        let set_open = {
            let open_ids = open_ids.clone();
            let state = state.clone();
            move |id: &'static str, is_open: bool| {
                let next = with_toggled(&open_ids.peek(), id, is_open);
                state.set(Some(next));
            }
        };
        let toggle = {
            let open_ids = open_ids.clone();
            let set_open = set_open.clone();
            move |id: &'static str| {
                let is_open = open_ids.peek().contains(&id);
                set_open(id, !is_open);
            }
        };
        let press_lead = PRESS_LEAD_MS as f64;
        let steps = vec![
            AutoplayStep::new(2600.0, {
                let press = press.clone();
                move || press.call(SHOWN_ID)
            }),
            AutoplayStep::new(press_lead, {
                let set_open = set_open.clone();
                move || set_open(SHOWN_ID, true)
            }),
            AutoplayStep::new(4200.0, move || press.call(SHOWN_ID)),
            AutoplayStep::new(press_lead, move || set_open(SHOWN_ID, false)),
        ];
        let options = AutoplayOptions::new()
            .loop_after(2400.0)
            .on_reset(move || state.set(None));
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let shown_ids = open_ids();
        let pressed_id = pressed();
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new().container().min_h(rems(61.0)),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(UsersIcon::new().look(Look::new().size_4()))
                                    .child(SECTION.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.lead),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .items_start()
                                    .gap_3()
                                    .at_container(px(576.0), |look| look.grid_cols(2))
                                    .at_container(px(896.0), |look| look.grid_cols(3))
                                    .at_container(px(1152.0), |look| look.grid_cols(4)),
                            )
                            .role(Role::List)
                            .children(MEMBERS.iter().map(|member| {
                                div().id(member.id).child(
                                    MemberCard::new(member)
                                        .is_open(shown_ids.contains(&member.id))
                                        .is_pressed(pressed_id == Some(member.id))
                                        .on_toggle({
                                            let toggle = toggle.clone();
                                            move |id: &'static str| toggle(id)
                                        }),
                                )
                            }))
                            .child(div().child(OpeningCard::new())),
                    ),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
