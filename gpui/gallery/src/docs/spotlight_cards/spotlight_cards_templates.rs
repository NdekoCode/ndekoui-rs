use ndekoui_gpui::icons::{
    BellIcon, CalendarCheckIcon, GitPullRequestIcon, Icon, InboxIcon, RocketIcon, UsersIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::spotlight_cards::{SpotlightCard, SpotlightCards};

struct Template {
    name: &'static str,
    description: &'static str,
    steps: u32,
    icon: Icon,
}

const TEMPLATES: [Template; 6] = [
    Template {
        name: "Sprint board",
        description: "Two-week cycles with a backlog and a review column",
        steps: 5,
        icon: CalendarCheckIcon,
    },
    Template {
        name: "Bug triage",
        description: "Sort new reports by impact before they reach a sprint",
        steps: 4,
        icon: InboxIcon,
    },
    Template {
        name: "Launch checklist",
        description: "Everything that has to be true on release day",
        steps: 9,
        icon: RocketIcon,
    },
    Template {
        name: "Code review rota",
        description: "Share reviews fairly across the team each week",
        steps: 3,
        icon: GitPullRequestIcon,
    },
    Template {
        name: "Onboarding",
        description: "A first week plan for someone joining the team",
        steps: 7,
        icon: UsersIcon,
    },
    Template {
        name: "Incident follow-up",
        description: "Timeline, causes and actions after an outage",
        steps: 1,
        icon: BellIcon,
    },
];

fn steps_label(count: u32) -> String {
    if count == 1 {
        return "1 step".to_string();
    }
    format!("{count} steps")
}

fn template_card_of(template: Template) -> AnyElement {
    let icon = (template.icon)
        .draw()
        .look(Look::new().size_4())
        .into_any_element();

    SpotlightCard::new()
        .look(Look::new().p_4())
        .href("#")
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .size_8()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(icon),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .mt_4()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(template.name),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .mt_1()
                        .text_size(px(13.0)),
                )
                .child(template.description),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .mt_3()
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(steps_label(template.steps)),
        )
        .into_any_element()
}

pub struct SpotlightCardsTemplates {
    key: Key,
}

component!(SpotlightCardsTemplates);
ndekoui_gpui::default_new!(SpotlightCardsTemplates);

#[allow(dead_code)]
impl SpotlightCardsTemplates {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpotlightCardsTemplates {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        SpotlightCards::new()
            .look(
                Look::new()
                    .w_full()
                    .max_w(rems(48.0))
                    .sm(|look| look.grid_cols(2))
                    .lg(|look| look.grid_cols(3)),
            )
            .children(TEMPLATES.into_iter().map(|item| template_card_of(item)))
    }
}
