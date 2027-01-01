use ndekoui_gpui::motion::{
    Carry, CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap, without_moves,
};
use ndekoui_gpui::prelude::*;

const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitionPanelVariants {
    pub enter: Target,
    pub center: Target,
    pub exit: Target,
}

impl Default for TransitionPanelVariants {
    fn default() -> Self {
        Self {
            enter: Target::NONE,
            center: Target::NONE,
            exit: Target::NONE,
        }
    }
}

fn panel_motion(
    variants: TransitionPanelVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.enter,
        animate: variants.center,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

fn key_of_index(index: &usize) -> usize {
    *index
}

pub struct TransitionPanel {
    key: Key,
    active_index: usize,
    panel: Option<Callback<usize, AnyElement>>,
    look: Look,
    transition: Transition,
    variants: TransitionPanelVariants,
}

component!(TransitionPanel);
ndekoui_gpui::default_new!(TransitionPanel);

impl TransitionPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            active_index: 0,
            panel: None,
            look: Look::new(),
            transition: DEFAULT_TRANSITION,
            variants: TransitionPanelVariants::default(),
        }
    }

    pub fn active_index(mut self, active_index: usize) -> Self {
        self.active_index = active_index;
        self
    }

    pub fn panel(mut self, panel: impl Fn(usize) -> AnyElement + 'static) -> Self {
        self.panel = Some(Callback::new(panel));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }

    pub fn variants(mut self, variants: TransitionPanelVariants) -> Self {
        self.variants = variants;
        self
    }
}

impl RenderOnce for TransitionPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let motion = panel_motion(self.variants, self.transition, should_reduce_motion);
        let swap = use_swap(window, cx, &self.active_index, key_of_index);
        let mut panels = Vec::new();
        for row in swap.rows() {
            let content = self.panel.as_ref().map(|panel| panel.call(row.item));
            let panel = MovingPanel {
                key: Key::here().named(row.key),
                presence: row.presence,
                motion,
                content,
            };
            panels.push(panel);
        }
        let look = Look::new().relative();
        div().look(cn([look, self.look])).children(panels)
    }
}

struct MovingPanel {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    content: Option<AnyElement>,
}

component!(MovingPanel);

impl RenderOnce for MovingPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        div()
            .look(presence.look())
            .children(self.content)
            .carried(presence)
    }
}
