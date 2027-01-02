use ndekoui_gpui::icons::{CheckIcon, InboxIcon, PlayIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::mesh_tile::MeshTile;

use super::data::SceneId;
use super::use_scene_loops::{SceneLoop, ScenePlay};

const RUN_BAR_SHARES: [f32; 3] = [0.6, 0.4, 1.0 / 3.0];

const EMPTY_AGENT_SLOTS: [usize; 2] = [1, 2];

const TOOL_SLOTS: [usize; 4] = [0, 1, 2, 3];

const RISE_OFFSETS: [f32; 3] = [0.28, 0.5, 0.72];

const ROW_LOOP: SceneLoop = SceneLoop {
    pose: breathe,
    ms: 3600,
    stagger: 600,
    resting_opacity: 1.0,
};

const RISE_LOOP: SceneLoop = SceneLoop {
    pose: rise,
    ms: 3200,
    stagger: 1000,
    resting_opacity: 0.0,
};

const SLOT_LOOP: SceneLoop = SceneLoop {
    pose: light_up,
    ms: 3200,
    stagger: 800,
    resting_opacity: 0.0,
};

const GHOST_LOOP: SceneLoop = SceneLoop {
    pose: haunt,
    ms: 3600,
    stagger: 0,
    resting_opacity: 0.3,
};

fn between(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

/// 0 at both ends of the time, 1 in the middle.
fn there_and_back(time: f32) -> f32 {
    1.0 - (2.0 * time - 1.0).abs()
}

fn breathe(time: f32) -> Pose {
    Pose {
        opacity: between(0.45, 1.0, there_and_back(time)),
        ..Pose::REST
    }
}

fn rise(time: f32) -> Pose {
    const ARRIVES_AT: f32 = 0.3;
    if time < ARRIVES_AT {
        let share = time / ARRIVES_AT;
        return Pose {
            opacity: share,
            y: between(10.0, 0.0, share),
            scale: between(0.9, 1.0, share),
            ..Pose::REST
        };
    }
    let share = (time - ARRIVES_AT) / (1.0 - ARRIVES_AT);
    Pose {
        opacity: 1.0 - share,
        y: between(0.0, -26.0, share),
        ..Pose::REST
    }
}

fn light_up(time: f32) -> Pose {
    const IS_OUT_AT: f32 = 0.5;
    let share = (time / IS_OUT_AT).min(1.0);
    Pose {
        opacity: there_and_back(share),
        ..Pose::REST
    }
}

fn haunt(time: f32) -> Pose {
    let share = there_and_back(time);
    Pose {
        opacity: between(0.3, 0.75, share),
        scale: between(0.97, 1.0, share),
        ..Pose::REST
    }
}

fn dashed_look() -> Look {
    Look::new()
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
}

fn slot_look() -> Look {
    dashed_look()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .size(rems(3.5))
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
}

fn plus() -> impl IntoElement {
    PlusIcon::new().look(Look::new().size_4().opacity(0.6))
}

fn runs_art(play: ScenePlay) -> AnyElement {
    let row = dashed_look()
        .flex()
        .h_10()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3();
    let dot = dashed_look().size_4().flex_shrink_0().rounded_full();
    let bar = Look::new()
        .bg(theme().foreground.opacity(0.1))
        .h_1p5()
        .rounded_full();
    let play_key = Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md);
    div()
        .look(
            Look::new()
                .flex()
                .size_full()
                .flex_col()
                .justify_center()
                .gap_2p5(),
        )
        .children(
            RUN_BAR_SHARES
                .into_iter()
                .enumerate()
                .map(|(index, share)| {
                    let is_first = index == 0;
                    div()
                        .id(index)
                        .look(cn([row.clone(), play.look(ROW_LOOP, index)]))
                        .child(div().look(dot.clone()))
                        .child(div().look(bar.clone().w(relative(share))))
                        .when(is_first, |line| {
                            let icon = PlayIcon::new().look(Look::new().size_3());
                            line.child(div().look(play_key.clone()).child(icon))
                        })
                }),
        )
        .into_any_element()
}

fn inbox_art(play: ScenePlay) -> AnyElement {
    let chip = Look::new()
        .chip_3d(theme().success)
        .absolute()
        .bottom(relative(0.58))
        .translate_x(relative(-0.5))
        .flex()
        .size(px(18.0))
        .items_center()
        .justify_center()
        .rounded_full();
    let tray = Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_16()
        .items_center()
        .justify_center()
        .rounded(theme().radius_2xl);
    div()
        .look(
            Look::new()
                .relative()
                .flex()
                .size_full()
                .items_center()
                .justify_center(),
        )
        .children(RISE_OFFSETS.into_iter().enumerate().map(|(index, offset)| {
            let place = chip.clone().left(relative(offset));
            div()
                .id(index)
                .look(cn([place, play.look(RISE_LOOP, index)]))
                .child(CheckIcon::new().look(Look::new().size_3()))
        }))
        .child(
            div()
                .look(tray)
                .child(InboxIcon::new().look(Look::new().size_7())),
        )
        .into_any_element()
}

fn row_of_slots() -> Look {
    Look::new()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap_3()
}

fn tools_art(play: ScenePlay) -> AnyElement {
    let light = Look::new()
        .bg(theme().primary.opacity(0.1))
        .absolute()
        .inset_0()
        .rounded(theme().radius_xl);
    div()
        .look(row_of_slots())
        .children(TOOL_SLOTS.into_iter().map(|slot| {
            let lit = cn([light.clone(), play.look(SLOT_LOOP, slot)]);
            div()
                .id(slot)
                .look(slot_look())
                .child(div().look(lit))
                .child(plus())
        }))
        .into_any_element()
}

fn agents_art(play: ScenePlay) -> AnyElement {
    let portrait = Look::new().size(rems(3.5)).rounded(theme().radius_xl);
    div()
        .look(row_of_slots())
        .child(
            div()
                .look(play.look(GHOST_LOOP, 0))
                .child(MeshTile::new().seed("Planner").look(portrait)),
        )
        .children(
            EMPTY_AGENT_SLOTS
                .into_iter()
                .map(|slot| div().id(slot).look(slot_look()).child(plus())),
        )
        .into_any_element()
}

pub struct SceneArt {
    key: Key,
    scene_id: SceneId,
    is_playing: bool,
}

component!(SceneArt);

impl SceneArt {
    #[track_caller]
    pub fn new(scene_id: SceneId) -> Self {
        Self {
            key: Key::here(),
            scene_id,
            is_playing: false,
        }
    }

    pub fn is_playing(mut self, is_playing: bool) -> Self {
        self.is_playing = is_playing;
        self
    }
}

impl RenderOnce for SceneArt {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let play = ScenePlay::new(self.is_playing, cx);
        let art = match self.scene_id {
            SceneId::Runs => runs_art(play),
            SceneId::Inbox => inbox_art(play),
            SceneId::Tools => tools_art(play),
            SceneId::Agents => agents_art(play),
        };
        div()
            .look(Look::new().h_40().w_full().max_w(rems(20.0)))
            .data("aria-hidden", true)
            .child(art)
    }
}
