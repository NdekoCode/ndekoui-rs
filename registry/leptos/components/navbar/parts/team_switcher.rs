use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronsUpDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::morphing_label::MorphingLabel;

const TEAM_MARK: &str = "size-6 rounded-md";

fn team_item_of(team: &'static str) -> impl IntoView + use<> {
    view! {
        <DropdownMenuRadioItem value=team close_on_click=true>
            <CompanyMark seed=team.to_string() class=TEAM_MARK />
            {team}
        </DropdownMenuRadioItem>
    }
}

/// A ghost button with the current team's mark and name, opening the teams
/// to switch to.
#[component]
pub fn TeamSwitcher(teams: &'static [&'static str], default_team: &'static str) -> impl IntoView {
    let selected_team = RwSignal::new(default_team.to_string());
    let select_team = Callback::new(move |team: String| selected_team.set(team));
    let button_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Default);
    let trigger_class = cn(&[&button_classes, "gap-2 px-1.5"]);
    let team_items = move || {
        let team_items = teams.iter().copied().map(team_item_of);
        team_items.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class>
                <CompanyMark seed=selected_team class=TEAM_MARK />
                <MorphingLabel value=selected_team>{selected_team.get_untracked()}</MorphingLabel>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuRadioGroup value=selected_team on_value_change=select_team>
                    {team_items}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
