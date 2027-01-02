use gpui::Role;
use ndekoui_gpui::icons::{ChevronsUpDownIcon, GitBranchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;

struct Project {
    name: &'static str,
    branches: &'static [&'static str],
}

struct Team {
    name: &'static str,
    projects: &'static [Project],
}

static TEAMS: [Team; 2] = [
    Team {
        name: "Halden",
        projects: &[
            Project {
                name: "Online store",
                branches: &["main", "price-tags", "summer-sale"],
            },
            Project {
                name: "Warehouse app",
                branches: &["main", "label-printer"],
            },
        ],
    },
    Team {
        name: "Harbor Freight Co",
        projects: &[
            Project {
                name: "Parcel tracking",
                branches: &["main", "map-view"],
            },
            Project {
                name: "Driver app",
                branches: &["main"],
            },
        ],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
struct Place {
    team: &'static str,
    project: &'static str,
    branch: &'static str,
}

const START: Place = Place {
    team: "Halden",
    project: "Online store",
    branch: "price-tags",
};

fn team_of(name: &str) -> &'static Team {
    let found = TEAMS.iter().find(|team| team.name == name);
    found.unwrap_or(&TEAMS[0])
}

fn project_of(team: &'static Team, name: &str) -> &'static Project {
    let found = team.projects.iter().find(|project| project.name == name);
    found.unwrap_or(&team.projects[0])
}

fn place_in(team_name: &str, project_name: &str, branch_name: &str) -> Place {
    let team = team_of(team_name);
    let project = project_of(team, project_name);
    let mut branches = project.branches.iter().copied();
    let found = branches.find(|branch| *branch == branch_name);
    Place {
        team: team.name,
        project: project.name,
        branch: found.unwrap_or("main"),
    }
}

fn team_names() -> Vec<&'static str> {
    let names = TEAMS.iter().map(|team| team.name);
    names.collect()
}

fn project_names(place: Place) -> Vec<&'static str> {
    let projects = team_of(place.team).projects.iter();
    let names = projects.map(|project| project.name);
    names.collect()
}

fn branch_names(place: Place) -> Vec<&'static str> {
    let project = project_of(team_of(place.team), place.project);
    project.branches.to_vec()
}

fn message_of(place: Place) -> String {
    format!("{}, {}, branch {}", place.team, place.project, place.branch)
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_wrap()
        .items_center()
        .gap_x_0p5()
        .gap_y_1()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn crumb_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .min_w_0()
        .max_w(rems(11.0))
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn slash_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground.opacity(0.6))
        .text_sm()
        .line_height(rems(1.25))
        .select_none()
}

struct Crumb {
    key: Key,
    label: &'static str,
    value: &'static str,
    options: Vec<&'static str>,
    on_choose: EventHandler<String>,
    children: Vec<AnyElement>,
}

component!(Crumb);

impl Crumb {
    #[track_caller]
    pub fn new(options: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: "",
            options,
            on_choose: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_choose(mut self, on_choose: impl Fn(String) + 'static) -> Self {
        self.on_choose = Callback::new(on_choose);
        self
    }
}

impl ParentElement for Crumb {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Crumb {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            options,
            on_choose,
            children,
            ..
        } = self;

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(crumb_look())
                    .aria_label(format!("{label}, {value}"))
                    .children(children)
                    .child(div().look(Look::new().truncate()).child(value))
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .child(DropdownMenuLabel::new().child(label))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(value)
                            .on_value_change(move |next: String| on_choose.call(next))
                            .children(options.into_iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(option)
                                    .value(option)
                                    .close_on_click(true)
                                    .child(option)
                            })),
                    ),
            )
    }
}

pub struct WorkspaceSwitcher08 {
    key: Key,
}

component!(WorkspaceSwitcher08);
ndekoui_gpui::default_new!(WorkspaceSwitcher08);

#[allow(dead_code)]
impl WorkspaceSwitcher08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let place = use_signal(window, cx, || START);
        let current = place();
        div()
            .look(bar_look())
            .role(Role::Navigation)
            .aria_label("Where you are")
            .child(
                Crumb::new(team_names())
                    .label("Organisation")
                    .value(current.team)
                    .on_choose({
                        let place = place.clone();
                        move |name: String| place.set(place_in(&name, "", ""))
                    })
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size(rems(1.125)).rounded(px(5.0)))
                            .seed(current.team)
                            .size(CompanyMarkSize::Sm),
                    ),
            )
            .child(
                div()
                    .look(slash_look())
                    .data("aria-hidden", true)
                    .child("/"),
            )
            .child(
                Crumb::new(project_names(current))
                    .label("Project")
                    .value(current.project)
                    .on_choose({
                        let current = current.clone();
                        let place = place.clone();
                        move |name: String| place.set(place_in(current.team, &name, ""))
                    }),
            )
            .child(
                div()
                    .look(slash_look())
                    .data("aria-hidden", true)
                    .child("/"),
            )
            .child(
                Crumb::new(branch_names(current))
                    .label("Branch")
                    .value(current.branch)
                    .on_choose({
                        let current = current.clone();
                        move |name: String| {
                            place.set(place_in(current.team, current.project, &name));
                        }
                    })
                    .child(
                        GitBranchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(LiveRegion::new().message(message_of(current)))
    }
}
