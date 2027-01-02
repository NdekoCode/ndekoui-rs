use gpui::Role;
use ndekoui_gpui::icons::CircleAlertIcon;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::selected_mark::SelectedMark;

use super::parts::morph_label::MorphLabel;
use super::parts::team_tile::TeamTile;
use super::parts::teams::{TEAMS, Team, member_count_label_of};

fn command_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .h_auto()
        .w_full()
        .max_w(rems(22.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn gem_look() -> Look {
    Look::new()
        .gem_plate(theme().destructive)
        .flex()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
}

const TRAVEL: Transition = Transition::spring(0.3, 0.0);

const INSTANT: Transition = Transition::Instant;

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    TRAVEL
}

fn team_by_id(team_id: &str) -> Team {
    let found = TEAMS.iter().find(|team| team.id == team_id);
    if let Some(team) = found {
        return *team;
    }
    TEAMS[0]
}

struct CurrentMark {
    key: Key,
    group: TravelGroup,
    transition: Transition,
}

component!(CurrentMark);

impl CurrentMark {
    #[track_caller]
    pub fn new(group: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            group,
            transition,
        }
    }
}

impl RenderOnce for CurrentMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group, transition, ..
        } = self;

        let mark = use_travel(window, cx, group, transition);
        div()
            .look(Look::new().flex())
            .child(SelectedMark::new().label("Current team"))
            .carried(mark)
    }
}

struct TeamItem {
    key: Key,
    team: Team,
    is_current: bool,
    team_id: Signal<String>,
    mark: TravelGroup,
    travel: Transition,
}

component!(TeamItem);

impl TeamItem {
    #[track_caller]
    pub fn new(team: Team, team_id: Signal<String>, mark: TravelGroup, travel: Transition) -> Self {
        Self {
            key: Key::here(),
            team,
            is_current: false,
            team_id,
            mark,
            travel,
        }
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }
}

impl RenderOnce for TeamItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            team,
            is_current,
            team_id,
            mark,
            travel,
            ..
        } = self;

        let team_id = team_id;
        let select_team = {
            let team = team.clone();
            move |_: String| team_id.set(team.id.to_string())
        };
        let aria_current = is_current.to_string();
        let member_count = member_count_label_of(team.member_count);
        CommandItem::new()
            .look(Look::new().h_9())
            .value(team.name)
            .on_select(select_team)
            .aria_current(aria_current)
            .child(TeamTile::new().name(team.name).color(team.color))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(team.name),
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
                    .child(member_count),
            )
            .child(
                div()
                    .look(Look::new().flex().w(px(18.0)).justify_end())
                    .when(is_current, |parent| {
                        parent.child(CurrentMark::new(mark, travel))
                    }),
            )
    }
}

pub struct Teams09 {
    key: Key,
}

component!(Teams09);
ndekoui_gpui::default_new!(Teams09);

#[allow(dead_code)]
impl Teams09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let mark = use_travel_group(window, cx);
        let query = use_signal(window, cx, String::new);
        let team_id = use_signal(window, cx, || TEAMS[0].id.to_string());
        let current = team_by_id(&team_id.read());
        let travel = travel_of(should_reduce_motion());
        let typed = query.read().clone();
        Command::new()
            .look(command_look())
            .label("Move FRN-148 to a team")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .pt_3()
                            .pb_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(gem_look())
                            .role(Role::Image)
                            .aria_label("Bug")
                            .child(
                                CircleAlertIcon::new()
                                    .look(Look::new().size_2p5())
                                    .stroke_width(2.5),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground).tabular())
                            .child("FRN-148"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("in"),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(MorphLabel::new().value(current.id).content({
                                let current = current.clone();
                                move || current.name
                            })),
                    ),
            )
            .child(
                CommandInput::new()
                    .value(typed.clone())
                    .on_value_change({
                        let query = query.clone();
                        move |next: String| query.set(next)
                    })
                    .placeholder("Move to a team")
                    .aria_label("Find a team"),
            )
            .child(
                AnimatedSize::new().child(
                    CommandList::new()
                        .look(Look::new().max_h_72())
                        .child(
                            CommandEmpty::new()
                                .look(Look::new().flex().flex_col().items_center().gap_2().py_6())
                                .child(div().child(format!("No team matches “{typed}”")))
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| query.set(String::new()))
                                        .child("Clear search"),
                                ),
                        )
                        .child(CommandGroup::new().heading("Teams").children(
                            TEAMS.into_iter().map(|team| {
                                TeamItem::new(team, team_id, mark, travel)
                                    .key(team.id)
                                    .is_current(team.id == current.id)
                            }),
                        )),
                ),
            )
    }
}
