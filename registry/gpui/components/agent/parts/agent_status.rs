use ndekoui_gpui::icons::{CircleCheckIcon, CircleXIcon, HandIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{AgentStatus as AgentState, RunAgent};
use crate::components::ui::chat_motion::Swap;

pub const AGENT_STATES: [AgentState; 5] = [
    AgentState::Idle,
    AgentState::Running,
    AgentState::Waiting,
    AgentState::Failed,
    AgentState::Done,
];

pub const MAX_PULSING: usize = 3;

fn ring_timing_look() -> Look {
    Look::new().animation_duration(2000)
}

pub const fn status_word_of(state: AgentState) -> &'static str {
    match state {
        AgentState::Idle => "Idle",
        AgentState::Running => "Running",
        AgentState::Waiting => "Waiting on you",
        AgentState::Failed => "Failed",
        AgentState::Done => "Done",
    }
}

fn dot_tone_of(state: AgentState) -> Look {
    match state {
        AgentState::Idle => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        AgentState::Running => Look::new().bg(theme().info),
        AgentState::Waiting => Look::new().bg(theme().warning),
        AgentState::Failed => Look::new().bg(theme().destructive),
        AgentState::Done => Look::new().bg(theme().success),
    }
}

fn label_tone_of(state: AgentState) -> Look {
    match state {
        AgentState::Idle => Look::new().text_color(theme().muted_foreground),
        AgentState::Running => Look::new().text_color(theme().foreground),
        AgentState::Waiting => Look::new().text_color(theme().warning_foreground),
        AgentState::Failed => Look::new().text_color(theme().destructive_ink),
        AgentState::Done => Look::new().text_color(theme().muted_foreground),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentStatusSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl AgentStatusSize {
    fn dot_look(self) -> Look {
        match self {
            Self::Sm => Look::new().size_1p5(),
            Self::Md => Look::new().size_2(),
            Self::Lg => Look::new().size_2p5(),
        }
    }

    fn mark_look(self) -> Look {
        match self {
            Self::Sm => Look::new().size_3(),
            Self::Md => Look::new().size_3p5(),
            Self::Lg => Look::new().size_4(),
        }
    }
}

pub fn pulsing_ids_of(agents: &[RunAgent]) -> Vec<String> {
    let running = agents
        .iter()
        .filter(|agent| agent.status == AgentState::Running);
    let pulsing = running.take(MAX_PULSING);
    let ids = pulsing.map(|agent| agent.id.clone());
    ids.collect()
}

fn status_words() -> Vec<String> {
    let words = AGENT_STATES.map(|state| status_word_of(state).to_string());
    words.to_vec()
}

fn is_pulsing_of(state: AgentState, is_still: bool) -> bool {
    let is_running = state == AgentState::Running;
    is_running && !is_still
}

pub struct AgentStatusDot {
    key: Key,
    status: AgentState,
    size: AgentStatusSize,
    is_labelled: bool,
    is_still: bool,
    look: Option<Look>,
}

component!(AgentStatusDot);

#[allow(dead_code)]
impl AgentStatusDot {
    #[track_caller]
    pub fn new(status: AgentState) -> Self {
        Self {
            key: Key::here(),
            status,
            size: Default::default(),
            is_labelled: false,
            is_still: false,
            look: None,
        }
    }

    pub fn size(mut self, size: AgentStatusSize) -> Self {
        self.size = size;
        self
    }

    pub fn is_labelled(mut self, is_labelled: bool) -> Self {
        self.is_labelled = is_labelled;
        self
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentStatusDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status,
            size,
            is_labelled,
            is_still,
            look,
            ..
        } = self;

        let is_pulsing = is_pulsing_of(status, is_still);
        let word = status_word_of(status);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new().relative().flex().flex_shrink_0(),
            size.dot_look(),
            caller_looks,
        ]);
        let tone = dot_tone_of(status);
        let dot_look = cn([
            Look::new()
                .relative()
                .size_full()
                .rounded_full()
                .transition(Moves::COLORS, 200, Curve::Default),
            tone,
        ]);
        div()
            .look(looks)
            .when(is_pulsing, |parent| {
                parent.child(
                    div()
                        .look(cn([
                            ring_timing_look(),
                            Look::new()
                                .bg(theme().info.opacity(0.4))
                                .absolute()
                                .inset_0()
                                .animate(Animation::Ping)
                                .rounded_full()
                                .motion_reduce(|look| look.hidden()),
                        ]))
                        .data("aria-hidden", true),
                )
            })
            .child(div().look(dot_look).data("aria-hidden", true))
            .when(is_labelled, |parent| {
                parent.child(div().look(Look::new().sr_only()).child(word))
            })
    }
}

struct StatusGlyph {
    key: Key,
    status: AgentState,
    size: AgentStatusSize,
    is_still: bool,
}

component!(StatusGlyph);

impl StatusGlyph {
    #[track_caller]
    pub fn new(status: AgentState, size: AgentStatusSize) -> Self {
        Self {
            key: Key::here(),
            status,
            size,
            is_still: false,
        }
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }
}

impl RenderOnce for StatusGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status,
            size,
            is_still,
            ..
        } = self;

        let box_look = size.mark_look();
        if status == AgentState::Waiting {
            let looks = cn([Look::new().text_color(theme().warning_foreground), box_look]);
            return HandIcon::new().look(looks).into_any_element();
        }
        if status == AgentState::Failed {
            let looks = cn([Look::new().text_color(theme().destructive_ink), box_look]);
            return CircleXIcon::new().look(looks).into_any_element();
        }
        if status == AgentState::Done {
            let looks = cn([Look::new().text_color(theme().success_foreground), box_look]);
            return CircleCheckIcon::new().look(looks).into_any_element();
        }
        let looks = cn([Look::new().flex().items_center().justify_center(), box_look]);
        div()
            .look(looks)
            .child(AgentStatusDot::new(status).size(size).is_still(is_still))
            .into_any_element()
    }
}

pub struct AgentStatusMark {
    key: Key,
    status: AgentState,
    size: AgentStatusSize,
    is_still: bool,
    look: Option<Look>,
}

component!(AgentStatusMark);

#[allow(dead_code)]
impl AgentStatusMark {
    #[track_caller]
    pub fn new(status: AgentState) -> Self {
        Self {
            key: Key::here(),
            status,
            size: Default::default(),
            is_still: false,
            look: None,
        }
    }

    pub fn size(mut self, size: AgentStatusSize) -> Self {
        self.size = size;
        self
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentStatusMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status,
            size,
            is_still,
            look,
            ..
        } = self;

        let box_look = size.mark_look();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new().flex().flex_shrink_0(),
            box_look.clone(),
            caller_looks,
        ]);
        div().look(looks).data("aria-hidden", true).child(
            Swap::new()
                .look(box_look)
                .swap_key(status.name())
                .content(move || StatusGlyph::new(status, size).is_still(is_still)),
        )
    }
}

pub struct AgentStatus {
    key: Key,
    status: AgentState,
    show_label: bool,
    reserve_width: bool,
    size: AgentStatusSize,
    is_still: bool,
    look: Option<Look>,
}

component!(AgentStatus);

#[allow(dead_code)]
impl AgentStatus {
    #[track_caller]
    pub fn new(status: AgentState) -> Self {
        Self {
            key: Key::here(),
            status,
            show_label: true,
            reserve_width: false,
            size: Default::default(),
            is_still: false,
            look: None,
        }
    }

    pub fn show_label(mut self, show_label: bool) -> Self {
        self.show_label = show_label;
        self
    }

    pub fn reserve_width(mut self, reserve_width: bool) -> Self {
        self.reserve_width = reserve_width;
        self
    }

    pub fn size(mut self, size: AgentStatusSize) -> Self {
        self.size = size;
        self
    }

    pub fn is_still(mut self, is_still: bool) -> Self {
        self.is_still = is_still;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentStatus {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status,
            show_label,
            reserve_width,
            size,
            is_still,
            look,
            ..
        } = self;

        if !show_label {
            return AgentStatusDot::new(status)
                .look(look.unwrap_or_default())
                .size(size)
                .is_labelled(true)
                .is_still(is_still)
                .into_any_element();
        }
        let word = status_word_of(status);
        let tone = label_tone_of(status);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .flex()
                .items_center()
                .gap_1()
                .text_xs()
                .line_height(rems(1.0))
                .transition(Moves::COLORS, 200, Curve::Default),
            tone,
            caller_looks,
        ]);
        div()
            .look(looks)
            .child(AgentStatusMark::new(status).size(size).is_still(is_still))
            .map(|parent| {
                if reserve_width {
                    return parent.child(WordRoll::new().text(word).labels(status_words()));
                }
                parent.child(WordRoll::new().text(word))
            })
            .into_any_element()
    }
}
