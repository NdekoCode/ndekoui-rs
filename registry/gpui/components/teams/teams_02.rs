use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronsUpDownIcon, PlusIcon, SettingsIcon, UsersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::parts::morph_label::MorphLabel;
use super::parts::sliding_count::SlidingCount;
use super::parts::swap::Swap;
use super::parts::team_tile::TeamTile;
use super::parts::teams::{TEAMS, Team, member_count_label_of};

fn trigger_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded_full()
        .bg(theme().card)
        .pl_1()
        .pr_2p5()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.04))
        })
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn count_of(count: usize) -> String {
    count.to_string()
}

fn trigger_label_of(team: Team) -> String {
    let members = member_count_label_of(team.member_count);
    format!("Team: {}, {members}. Switch team", team.name)
}

fn team_by_id(team_id: &str) -> Team {
    let found = TEAMS.iter().find(|team| team.id == team_id);
    if let Some(team) = found {
        return *team;
    }
    TEAMS[0]
}

struct TeamRow {
    key: Key,
    team: Team,
}

roots!(TeamRow);

impl TeamRow {
    #[track_caller]
    pub fn new(team: Team) -> Self {
        Self {
            key: Key::here(),
            team,
        }
    }
}

impl RenderRoots for TeamRow {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { team, .. } = self;

        Roots::new()
            .child(TeamTile::new().name(team.name).color(team.color))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(team.name),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(team.member_count.to_string())
                    .child(div().look(Look::new().sr_only()).child(" members")),
            )
    }
}

pub struct Teams02 {
    key: Key,
}

component!(Teams02);
ndekoui_gpui::default_new!(Teams02);

#[allow(dead_code)]
impl Teams02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_id = use_signal(window, cx, || TEAMS[0].id.to_string());
        let current = team_by_id(&current_id.read());
        let trigger_label = trigger_label_of(current);
        let switch_team = move |value: String| {
            let is_team = TEAMS.iter().any(|team| team.id == value);
            if is_team {
                current_id.set(value);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look())
                    .aria_label(trigger_label)
                    .child(Swap::new().swap_key(current.id).content({
                        let current = current.clone();
                        move || TeamTile::new().name(current.name).color(current.color)
                    }))
                    .child(MorphLabel::new().value(current.id).content({
                        let current = current.clone();
                        move || current.name
                    }))
                    .child(
                        SlidingCount::new(count_of)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .value(current.member_count),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_72())
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Teams"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(current.id)
                                    .on_value_change(switch_team)
                                    .children(TEAMS.into_iter().map(|team| {
                                        DropdownMenuRadioItem::new()
                                            .key(team.id)
                                            .look(Look::new().h_9())
                                            .value(team.id)
                                            .close_on_click(true)
                                            .children(TeamRow::new(team).roots(window, cx))
                                    })),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .child(SettingsIcon::new())
                            .child(format!("Settings of {}", current.name)),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(UsersIcon::new())
                            .child("All teams"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(PlusIcon::new())
                            .child("Create team"),
                    ),
            )
    }
}
