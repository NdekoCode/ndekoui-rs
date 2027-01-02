use ndekoui_gpui::icons::{ChevronsUpDownIcon, SettingsIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::workspace_switcher::parts::workspace::{
    WorkspaceFace, count_text, switch_chevron_look, switch_trigger_look,
};

#[derive(Clone)]
struct Workspace {
    name: &'static str,
    members: u32,
}

static WORKSPACES: [Workspace; 3] = [
    Workspace {
        name: "Halden",
        members: 18,
    },
    Workspace {
        name: "Harbor Freight Co",
        members: 6,
    },
    Workspace {
        name: "Side projects",
        members: 1,
    },
];

fn hint_of(name: &str) -> String {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    let workspace = found.unwrap_or(&WORKSPACES[0]);
    count_text(workspace.members, "member", "members")
}

pub struct WorkspaceSwitcher01 {
    key: Key,
}

component!(WorkspaceSwitcher01);
ndekoui_gpui::default_new!(WorkspaceSwitcher01);

#[allow(dead_code)]
impl WorkspaceSwitcher01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chosen = use_signal(window, cx, || WORKSPACES[0].name.to_string());
        div()
            .look(Look::new().w_full().max_w_64())
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(switch_trigger_look())
                            .child(WorkspaceFace::new().name(chosen()).hint(hint_of(&chosen())))
                            .child(ChevronsUpDownIcon::new().look(switch_chevron_look())),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w_64())
                            .child(DropdownMenuLabel::new().child("Workspaces"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(chosen())
                                    .on_value_change({
                                        let chosen = chosen.clone();
                                        move |next: String| chosen.set(next)
                                    })
                                    .children(WORKSPACES.iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option.name)
                                            .value(option.name)
                                            .close_on_click(true)
                                            .child(
                                                MeshTile::new()
                                                    .look(
                                                        Look::new()
                                                            .size_5()
                                                            .rounded(theme().radius_sm),
                                                    )
                                                    .seed(option.name)
                                                    .size(MeshTileSize::Sm),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child(option.name),
                                            )
                                    })),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(move |_| {
                                        toast::message(
                                            "The workspace settings would open here",
                                            ToastOptions::new(),
                                        );
                                    })
                                    .child(SettingsIcon::new())
                                    .child("Workspace settings"),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(format!("{chosen} is open")))
    }
}
