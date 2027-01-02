use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ChevronRightIcon, ChevronsUpDownIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    WorkspaceFace, count_text, switch_chevron_look, switch_trigger_look,
};

struct Organisation {
    name: &'static str,
    projects: &'static [&'static str],
}

static ORGANISATIONS: [Organisation; 4] = [
    Organisation {
        name: "Halden",
        projects: &[
            "Online store",
            "Warehouse app",
            "Brand site",
            "Price engine",
        ],
    },
    Organisation {
        name: "Harbor Freight Co",
        projects: &["Parcel tracking", "Driver app"],
    },
    Organisation {
        name: "Kestrel Studio",
        projects: &["Portfolio"],
    },
    Organisation {
        name: "Side projects",
        projects: &[],
    },
];

fn organisation_of(name: &str) -> &'static Organisation {
    let found = ORGANISATIONS
        .iter()
        .find(|organisation| organisation.name == name);
    found.unwrap_or(&ORGANISATIONS[0])
}

fn project_count_of(organisation: &Organisation) -> String {
    let count = organisation.projects.len() as u32;
    count_text(count, "project", "projects")
}

fn panes_look() -> Look {
    Look::new().grid().grid_cols(2)
}

fn pane_look() -> Look {
    Look::new()
        .flex()
        .max_h_72()
        .min_h(rems(13.0))
        .flex_col()
        .gap_px()
        .overflow_y_scroll()
        .p_1p5()
}

fn heading_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_2()
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.07))
        })
        .svg_look(|look| {
            look.text_color(theme().muted_foreground)
                .size_3p5()
                .flex_shrink_0()
        })
}

fn no_project_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .px_3()
        .text_center()
        .text_xs()
        .line_height(rems(1.0))
        .balance()
}

pub struct WorkspaceSwitcher03 {
    key: Key,
}

component!(WorkspaceSwitcher03);
ndekoui_gpui::default_new!(WorkspaceSwitcher03);

#[allow(dead_code)]
impl WorkspaceSwitcher03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let shown = use_signal(window, cx, || ORGANISATIONS[0].name);
        let owner = use_signal(window, cx, || ORGANISATIONS[0].name);
        let project = use_signal(window, cx, || ORGANISATIONS[0].projects[1]);
        let organisation = organisation_of(shown());
        let has_projects = !organisation.projects.is_empty();
        let follow_open = {
            let is_open = is_open.clone();
            let owner = owner.clone();
            let shown = shown.clone();
            move |(next, _): (bool, OpenChangeReason)| {
                is_open.set(next);
                if next {
                    shown.set(owner());
                }
            }
        };
        div()
            .look(Look::new().w_full().max_w_72())
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change(follow_open)
                    .child(
                        PopoverTrigger::new()
                            .look(switch_trigger_look())
                            .child(WorkspaceFace::new().name(project()).hint(owner()))
                            .child(ChevronsUpDownIcon::new().look(switch_chevron_look())),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w(px(416.0).min(vw(100.0) + px(-32.0))).p_0())
                            .align(Align::Start)
                            .child(
                                div()
                                    .look(panes_look())
                                    .child(
                                        div()
                                            .look(pane_look())
                                            .role(Role::Group)
                                            .aria_label("Organisations")
                                            .child(
                                                div().look(heading_look()).child("Organisations"),
                                            )
                                            .children(ORGANISATIONS.iter().map(|option| {
                                                html::button()
                                                    .key(option.name)
                                                    .look(row_look())
                                                    .aria_pressed(shown() == option.name)
                                                    .on_click({
                                                        let option = option;
                                                        let shown = shown.clone();
                                                        move |_| shown.set(option.name)
                                                    })
                                                    .child(
                                                        CompanyMark::new()
                                                            .look(
                                                                Look::new()
                                                                    .size_4()
                                                                    .rounded(px(4.0)),
                                                            )
                                                            .seed(option.name),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate(),
                                                            )
                                                            .child(option.name),
                                                    )
                                                    .child(ChevronRightIcon::new())
                                            })),
                                    )
                                    .child(
                                        div()
                                            .look(cn([
                                                pane_look(),
                                                Look::new().bg(theme().foreground.opacity(0.03)),
                                            ]))
                                            .role(Role::Group)
                                            .aria_label(format!(
                                                "Projects of {}",
                                                organisation.name
                                            ))
                                            .child(
                                                div()
                                                    .look(heading_look())
                                                    .child(project_count_of(organisation)),
                                            )
                                            .children(organisation.projects.iter().copied().map(
                                                |option| {
                                                    html::button()
                                                        .key(format!(
                                                            "{}-{option}",
                                                            organisation.name
                                                        ))
                                                        .look(row_look())
                                                        .aria_pressed(project() == option)
                                                        .on_click({
                                                            let is_open = is_open.clone();
                                                            let option = option;
                                                            let owner = owner.clone();
                                                            let project = project.clone();
                                                            let shown = shown.clone();
                                                            move |_| {
                                                                project.set(option);
                                                                owner.set(shown());
                                                                is_open.set(false);
                                                            }
                                                        })
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .min_w_0()
                                                                        .flex_1()
                                                                        .truncate(),
                                                                )
                                                                .child(option),
                                                        )
                                                        .when(project() == option, |parent| {
                                                            parent.child(CheckIcon::new())
                                                        })
                                                },
                                            ))
                                            .when(!has_projects, |parent| {
                                                parent.child(
                                                    div().look(no_project_look()).child(
                                                        "This organisation has no project yet",
                                                    ),
                                                )
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(format!("{project} in {owner} is open")))
    }
}
