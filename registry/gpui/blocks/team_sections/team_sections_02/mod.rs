pub mod data;
pub mod member_row;

use gpui::Role;
use ndekoui_gpui::icons::UsersIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};

use self::data::{GROUPS, Group, SECTION};
use self::member_row::MemberRow;

const FIRST_SHOWN_ID: &str = "ben";

const SECOND_SHOWN_ID: &str = "rosa";

const READ_MS: f64 = 3600.0;

type OpenIds = Option<Vec<&'static str>>;

fn open_ids_of(state: &OpenIds, should_reduce_motion: bool) -> Vec<&'static str> {
    if let Some(ids) = state {
        return ids.clone();
    }
    if should_reduce_motion {
        return vec![FIRST_SHOWN_ID];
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

fn people_word_of(count: usize) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

struct TeamGroup {
    key: Key,
    group: &'static Group,
    open_ids: Vec<&'static str>,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
}

component!(TeamGroup);

impl TeamGroup {
    #[track_caller]
    pub fn new(group: &'static Group, open_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            group,
            open_ids,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TeamGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            group,
            open_ids,
            pressed,
            on_toggle,
            ..
        } = self;

        let count = people_word_of(group.members.len());
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .px_3()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(group.name)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL)
                                    .tabular(),
                            )
                            .child(count),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .children(group.members.iter().map(|member| {
                        MemberRow::new(member)
                            .key(member.id)
                            .is_open(open_ids.contains(&member.id))
                            .is_pressed(pressed == Some(member.id))
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            })
                    })),
            )
    }
}

pub struct TeamSections02 {
    key: Key,
}

component!(TeamSections02);
ndekoui_gpui::default_new!(TeamSections02);

#[allow(dead_code)]
impl TeamSections02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TeamSections02 {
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
            AutoplayStep::new(2200.0, {
                let press = press.clone();
                move || press.call(FIRST_SHOWN_ID)
            }),
            AutoplayStep::new(press_lead, {
                let set_open = set_open.clone();
                move || set_open(FIRST_SHOWN_ID, true)
            }),
            AutoplayStep::new(READ_MS, {
                let press = press.clone();
                move || press.call(FIRST_SHOWN_ID)
            }),
            AutoplayStep::new(press_lead, {
                let set_open = set_open.clone();
                move || set_open(FIRST_SHOWN_ID, false)
            }),
            AutoplayStep::new(1200.0, {
                let press = press.clone();
                move || press.call(SECOND_SHOWN_ID)
            }),
            AutoplayStep::new(press_lead, {
                let set_open = set_open.clone();
                move || set_open(SECOND_SHOWN_ID, true)
            }),
            AutoplayStep::new(READ_MS, move || press.call(SECOND_SHOWN_ID)),
            AutoplayStep::new(press_lead, move || set_open(SECOND_SHOWN_ID, false)),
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
                Look::new().container().min_h(rems(56.0)),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .grid()
                            .max_w(rems(72.0))
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(896.0), |look| {
                                look.grid_columns(&[Track::Fr(2.0), Track::Fr(3.0)])
                                    .gap_16()
                            })
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .max_w(rems(36.0))
                                    .flex_col()
                                    .gap_3()
                                    .self_start(),
                            )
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
                    .child(div().look(Look::new().flex().flex_col().gap_8()).children(
                        GROUPS.iter().map(|group| {
                            TeamGroup::new(group, shown_ids.clone())
                                .key(group.id)
                                .when_some(pressed_id, |parent, pressed| parent.pressed(pressed))
                                .on_toggle({
                                    let toggle = toggle.clone();
                                    move |id: &'static str| toggle(id)
                                })
                        }),
                    )),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
