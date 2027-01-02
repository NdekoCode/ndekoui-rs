use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::morphing_label::MorphingLabel;

fn team_mark_look() -> Look {
    Look::new().size_6().rounded(theme().radius_md)
}

pub struct TeamSwitcher {
    key: Key,
    teams: &'static [&'static str],
    default_team: &'static str,
}

component!(TeamSwitcher);

#[allow(dead_code)]
impl TeamSwitcher {
    #[track_caller]
    pub fn new(teams: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            teams,
            default_team: "",
        }
    }

    pub fn default_team(mut self, default_team: &'static str) -> Self {
        self.default_team = default_team;
        self
    }
}

impl RenderOnce for TeamSwitcher {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            teams,
            default_team,
            ..
        } = self;

        let selected_team = use_signal(window, cx, || default_team.to_string());
        let current_team = selected_team();
        let button_looks = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
        let trigger_look = cn([button_looks, Look::new().gap_2().px_1p5()]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .child(
                        CompanyMark::new()
                            .look(team_mark_look())
                            .seed(current_team.clone()),
                    )
                    .child(MorphingLabel::new().value(current_team.clone()).content({
                        let current_team = current_team.clone();
                        move || current_team.clone()
                    }))
                    .child(
                        ChevronsUpDownIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
                    ),
            )
            .child(
                DropdownMenuContent::new().child(
                    DropdownMenuRadioGroup::new()
                        .value(current_team.clone())
                        .on_value_change(move |team: String| selected_team.set(team))
                        .children(teams.iter().copied().map(|team| {
                            DropdownMenuRadioItem::new()
                                .key(team)
                                .value(team)
                                .close_on_click(true)
                                .child(CompanyMark::new().look(team_mark_look()).seed(team))
                                .child(team)
                        })),
                ),
            )
    }
}
