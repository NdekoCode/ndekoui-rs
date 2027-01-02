use ndekoui_gpui::icons::{ChevronsUpDownIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::workspace_switcher::parts::workspace::{
    WorkspaceFace, switch_chevron_look, switch_trigger_look,
};

#[derive(Clone)]
struct Workspace {
    name: &'static str,
    seen: &'static str,
}

static WORKSPACES: [Workspace; 9] = [
    Workspace {
        name: "Alder Bakery",
        seen: "In March",
    },
    Workspace {
        name: "Elmhurst Clinic",
        seen: "Last month",
    },
    Workspace {
        name: "Halden",
        seen: "Just now",
    },
    Workspace {
        name: "Harbor Freight Co",
        seen: "20 min ago",
    },
    Workspace {
        name: "Juniper Garden Care",
        seen: "Last week",
    },
    Workspace {
        name: "Kestrel Studio",
        seen: "Yesterday",
    },
    Workspace {
        name: "Larkspur Hotel",
        seen: "In June",
    },
    Workspace {
        name: "Lumen Books",
        seen: "Never opened",
    },
    Workspace {
        name: "Pine and Oak",
        seen: "On Monday",
    },
];

const FIRST_RECENT: [&str; 3] = ["Halden", "Harbor Freight Co", "Kestrel Studio"];

const RECENT_COUNT: usize = 3;

fn seen_of(name: &str) -> &'static str {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    match found {
        Some(workspace) => workspace.seen,
        None => WORKSPACES[0].seen,
    }
}

fn moved_to_front(recent: &[&'static str], name: &'static str) -> Vec<&'static str> {
    let mut next = vec![name];
    let others = recent.iter().copied().filter(|other| *other != name);
    next.extend(others);
    next.truncate(RECENT_COUNT);
    next
}

fn rest_of(recent: &[&'static str]) -> Vec<&'static str> {
    let names = WORKSPACES.iter().map(|workspace| workspace.name);
    let rest = names.filter(|name| !recent.contains(name));
    rest.collect()
}

fn time_of(index: usize, name: &str) -> &'static str {
    if index == 0 {
        return "Open now";
    }
    seen_of(name)
}

fn key_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .text_xs()
        .line_height(rems(1.0))
}

pub struct WorkspaceSwitcher07 {
    key: Key,
}

component!(WorkspaceSwitcher07);
ndekoui_gpui::default_new!(WorkspaceSwitcher07);

#[allow(dead_code)]
impl WorkspaceSwitcher07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let recent = use_signal(window, cx, || FIRST_RECENT.to_vec());
        let current = recent.read().first().copied().unwrap_or(FIRST_RECENT[0]);
        let previous = recent.read().get(1).copied();
        let rest = rest_of(&recent.read());
        let open_workspace = {
            let recent = recent.clone();
            move |name: &'static str| {
                let next = moved_to_front(&recent.peek(), name);
                recent.set(next);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_72().flex_col().gap_2())
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(switch_trigger_look())
                            .child(WorkspaceFace::new().name(current).hint("Open now"))
                            .child(ChevronsUpDownIcon::new().look(switch_chevron_look())),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().max_h_80().w_72().overflow_y_scroll())
                            .child(
                                DropdownMenuGroup::new()
                                    .child(DropdownMenuGroupLabel::new().child("Recent"))
                                    .children(recent().into_iter().enumerate().map(
                                        |(index, name)| {
                                            DropdownMenuItem::new()
                                                .key(format!("recent-{name}"))
                                                .on_click({
                                                    let name = name;
                                                    let open_workspace = open_workspace.clone();
                                                    move |_| open_workspace(name)
                                                })
                                                .child(
                                                    CompanyMark::new()
                                                        .look(
                                                            Look::new()
                                                                .size_5()
                                                                .rounded(theme().radius_sm),
                                                        )
                                                        .seed(name),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .min_w_0()
                                                                .flex_1()
                                                                .truncate(),
                                                        )
                                                        .child(name),
                                                )
                                                .child(
                                                    div()
                                                        .look(key_look())
                                                        .child(time_of(index, name)),
                                                )
                                        },
                                    )),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuGroup::new()
                                    .child(DropdownMenuGroupLabel::new().child("All the others"))
                                    .children(rest.into_iter().map(|name| {
                                        DropdownMenuItem::new()
                                            .key(format!("rest-{name}"))
                                            .on_click({
                                                let name = name;
                                                let open_workspace = open_workspace.clone();
                                                move |_| open_workspace(name)
                                            })
                                            .child(
                                                CompanyMark::new()
                                                    .look(
                                                        Look::new()
                                                            .size_5()
                                                            .rounded(theme().radius_sm),
                                                    )
                                                    .seed(name),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child(name),
                                            )
                                    })),
                            ),
                    ),
            )
            .when_some(previous, |parent, previous| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .self_start(),
                        )
                        .variant(ButtonVariant::Ghost)
                        .on_click({
                            let previous = previous;
                            move |_| open_workspace(previous)
                        })
                        .child(UndoIcon::new())
                        .child(format!("Back to {previous}")),
                )
            })
            .child(LiveRegion::new().message(format!("{current} is open")))
    }
}
