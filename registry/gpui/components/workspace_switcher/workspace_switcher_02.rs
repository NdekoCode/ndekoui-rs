use ndekoui_gpui::icons::{CheckIcon, ChevronsUpDownIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    WorkspaceFace, switch_chevron_look, switch_trigger_look,
};

const WORKSPACES: [(&str, &str); 24] = [
    ("Halden", "Business"),
    ("Harbor Freight Co", "Team"),
    ("Kestrel Studio", "Team"),
    ("Pine and Oak", "Free"),
    ("Lumen Books", "Free"),
    ("Northlight Dental", "Team"),
    ("Alder Bakery", "Free"),
    ("Birchfield School", "Business"),
    ("Copper Lane Cafe", "Free"),
    ("Drift Surf Club", "Free"),
    ("Elmhurst Clinic", "Business"),
    ("Fable Toys", "Team"),
    ("Granite Works", "Business"),
    ("Hollow Tree Press", "Free"),
    ("Ivory Piano Rooms", "Free"),
    ("Juniper Garden Care", "Team"),
    ("Larkspur Hotel", "Business"),
    ("Marlow Cycles", "Team"),
    ("Nettle Tea House", "Free"),
    ("Orchard Street Dance", "Free"),
    ("Quarry Climbing", "Team"),
    ("Redwood Movers", "Business"),
    ("Saltmarsh Gallery", "Free"),
    ("Tidewater Boats", "Team"),
];

fn plan_of(name: &str) -> &'static str {
    let found = WORKSPACES.iter().find(|(workspace, _)| *workspace == name);
    match found {
        Some((_, plan)) => plan,
        None => WORKSPACES[0].1,
    }
}

fn hint_of(name: &str) -> String {
    format!("{} plan", plan_of(name))
}

pub struct WorkspaceSwitcher02 {
    key: Key,
}

component!(WorkspaceSwitcher02);
ndekoui_gpui::default_new!(WorkspaceSwitcher02);

#[allow(dead_code)]
impl WorkspaceSwitcher02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chosen = use_signal(window, cx, || "Marlow Cycles".to_string());
        let is_open = use_signal(window, cx, || false);
        div()
            .look(Look::new().w_full().max_w_72())
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change({
                        let is_open = is_open.clone();
                        move |(next, _): (bool, OpenChangeReason)| is_open.set(next)
                    })
                    .child(
                        PopoverTrigger::new()
                            .look(switch_trigger_look())
                            .child(
                                WorkspaceFace::new().name(chosen()).hint(hint_of(&chosen())),
                            )
                            .child(ChevronsUpDownIcon::new().look(switch_chevron_look())),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w_72().p_0())
                            .align(Align::Start)
                            .child(
                                Command::new()
                                    .label("Workspaces")
                                    .child(
                                        CommandInput::new()
                                            .placeholder("Search 24 workspaces")
                                            .aria_label("Search workspaces"),
                                    )
                                    .child(
                                        CommandList::new()
                                            .look(Look::new().max_h_64())
                                            .child(
                                                CommandEmpty::new().child("No workspace has that name"),
                                            )
                                            .child(
                                                CommandGroup::new()
                                                    .heading("Workspaces")
                                                    .children(
                                                        WORKSPACES
                                                            .into_iter()
                                                            .map(|(name, plan)| {
                                                                CommandItem::new()
                                                                    .key(name)
                                                                    .value(name)
                                                                    .on_select({
                                                                        let chosen = chosen.clone();
                                                                        let is_open = is_open.clone();
                                                                        let name = name;
                                                                        move |_: String| {
                                                                            chosen.set(name.to_string());
                                                                            is_open.set(false);
                                                                        }
                                                                    })
                                                                    .child(
                                                                        CompanyMark::new()
                                                                            .look(Look::new().size_5().rounded(theme().radius_sm))
                                                                            .seed(name),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().min_w_0().flex_1().truncate())
                                                                            .child(name),
                                                                    )
                                                                    .map(|parent| {
                                                                        if chosen() == name {
                                                                            return parent
                                                                                .child(CheckIcon::new().look(Look::new().size_4()))
                                                                                .child(div().look(Look::new().sr_only()).child("Open now"));
                                                                        }
                                                                        parent
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .text_xs()
                                                                                            .line_height(rems(1.0)),
                                                                                    )
                                                                                    .child(plan),
                                                                            )
                                                                    })
                                                            }),
                                                    ),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(format!("{chosen} is open")))
    }
}
