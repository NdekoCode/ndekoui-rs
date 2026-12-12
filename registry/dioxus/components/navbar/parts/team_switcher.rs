use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronsUpDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::morphing_label::MorphingLabel;

const TEAM_MARK: &str = "size-6 rounded-md";

/// A ghost button with the current team's mark and name, opening the teams
/// to switch to.
#[component]
pub fn TeamSwitcher(teams: &'static [&'static str], default_team: &'static str) -> Element {
    let mut selected_team = use_signal(|| default_team.to_string());
    let current_team = selected_team();
    let button_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
    let trigger_class = cn(&[&button_classes, "gap-2 px-1.5"]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class,
                CompanyMark { seed: current_team.clone(), class: TEAM_MARK }
                MorphingLabel { value: current_team.clone(), "{current_team}" }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5" }
            }
            DropdownMenuContent {
                DropdownMenuRadioGroup {
                    value: current_team.clone(),
                    on_value_change: move |team: String| selected_team.set(team),
                    for team in teams.iter().copied() {
                        DropdownMenuRadioItem {
                            key: "{team}",
                            value: team,
                            close_on_click: true,
                            CompanyMark { seed: team, class: TEAM_MARK }
                            "{team}"
                        }
                    }
                }
            }
        }
    }
}
