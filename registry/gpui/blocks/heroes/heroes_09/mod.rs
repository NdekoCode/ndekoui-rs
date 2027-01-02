pub mod agent_row;
pub mod data;
pub mod word_pill;

use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::agent_row::AgentRow;
use self::data::{AgentId, Change, HERO, INITIAL_CHANGE};
use self::word_pill::WordPill;

const DEMO_ORDER: [AgentId; 5] = [
    AgentId::Researcher,
    AgentId::Writer,
    AgentId::Reviewer,
    AgentId::Coder,
    AgentId::Planner,
];

const PICK_EVERY_MS: i32 = 2600;

fn changed_to(current: Change, agent: AgentId) -> Change {
    if current.to == agent {
        return current;
    }
    Change {
        id: current.id + 1,
        from: current.to,
        to: agent,
    }
}

pub struct Heroes09 {
    key: Key,
}

component!(Heroes09);
ndekoui_gpui::default_new!(Heroes09);

#[allow(dead_code)]
impl Heroes09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let change: Signal<Change> = use_signal(window, cx, || INITIAL_CHANGE);
        let (pressed, press) = use_press::<AgentId>(window, cx);
        let pick = {
            let change = change.clone();
            move |agent: AgentId| change.with_mut(|current| *current = changed_to(*current, agent))
        };
        let start_over = {
            let change = change.clone();
            move || change.set(INITIAL_CHANGE)
        };
        let autoplay = use_autoplay(
            window,
            cx,
            DEMO_ORDER
                .iter()
                .flat_map(|&agent| {
                    [
                        AutoplayStep::new(f64::from(PICK_EVERY_MS), {
                            let agent = agent.clone();
                            let press = press.clone();
                            move || press.call(agent)
                        }),
                        AutoplayStep::new(PRESS_LEAD_MS as f64, {
                            let pick = pick.clone();
                            move || pick(agent)
                        }),
                    ]
                })
                .collect::<Vec<_>>(),
            AutoplayOptions::new()
                .loop_after(f64::from(0))
                .on_reset(start_over),
        );
        let lit = change().to;
        let pressed_2 = pressed();
        let change_2 = change();
        div().look(Look::new().container()).child(
            div()
                .look(
                    Look::new()
                        .mx_auto()
                        .flex()
                        .max_w(rems(56.0))
                        .flex_col()
                        .items_center()
                        .gap_8()
                        .px_4()
                        .py_16()
                        .text_center()
                        .at_container(px(672.0), |look| look.gap_10().px_6().py_24()),
                )
                .child(
                    AgentRow::new(lit)
                        .when_some(pressed_2, |parent, pressed| parent.pressed(pressed))
                        .on_pick(pick),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_size(rems(2.25))
                                .line_height(relative(1.15))
                                .font_weight(FontWeight::SEMIBOLD)
                                .balance()
                                .at_container(px(672.0), |look| look.text_size(rems(3.0)))
                                .at_container(px(896.0), |look| look.text_size(rems(3.75))),
                        )
                        .child(HERO.title_start)
                        .child(
                            div()
                                .look(Look::new().mt_1().flex().w_full().justify_center())
                                .child(WordPill::new(change_2)),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .max_w(rems(36.0))
                                .text_base()
                                .line_height(rems(1.5)),
                        )
                        .child(HERO.description),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().justify_center().gap_2())
                        .child(
                            Button::new()
                                .size(ButtonSize::Lg)
                                .href("#")
                                .child(HERO.primary_action)
                                .child(ArrowRightIcon::new()),
                        )
                        .child(
                            Button::new()
                                .size(ButtonSize::Lg)
                                .variant(ButtonVariant::Outline)
                                .href("#")
                                .child(HERO.secondary_action),
                        ),
                )
                .child(autoplay.probe()),
        )
    }
}
