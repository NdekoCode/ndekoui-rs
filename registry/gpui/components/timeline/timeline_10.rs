use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BookOpenIcon, Icon, MessageCircleIcon, PencilIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::timeline::{Timeline, TimelineContent, TimelineItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionType {
    Post,
    Reply,
    Edit,
    Create,
}

#[derive(Clone)]
struct Activity {
    id: u32,
    user: &'static str,
    action: ActionType,
    seconds_ago: i32,
}

struct Action {
    icon: Icon,
    text: &'static str,
}

fn action_of(action_type: ActionType) -> &'static Action {
    match action_type {
        ActionType::Post => &Action {
            icon: BookOpenIcon,
            text: "wrote a new post",
        },
        ActionType::Reply => &Action {
            icon: MessageCircleIcon,
            text: "replied to a comment",
        },
        ActionType::Edit => &Action {
            icon: PencilIcon,
            text: "edited a post",
        },
        ActionType::Create => &Action {
            icon: PlusIcon,
            text: "created a new project",
        },
    }
}

const ITEMS: &[Activity] = &[
    Activity {
        id: 1,
        user: "Matt",
        action: ActionType::Post,
        seconds_ago: 59,
    },
    Activity {
        id: 2,
        user: "Matt",
        action: ActionType::Reply,
        seconds_ago: 180,
    },
    Activity {
        id: 3,
        user: "Matt",
        action: ActionType::Edit,
        seconds_ago: 300,
    },
    Activity {
        id: 4,
        user: "Matt",
        action: ActionType::Create,
        seconds_ago: 600,
    },
];

const SECONDS_PER_MINUTE: i32 = 60;

const SECONDS_PER_HOUR: i32 = 3600;

const SECONDS_PER_DAY: i32 = 86400;

fn link_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn count_of(value: i32, unit: &str) -> String {
    if value == 1 {
        return format!("1 {unit} ago");
    }
    format!("{value} {unit}s ago")
}

fn relative_time_of(seconds_ago: i32) -> String {
    if seconds_ago < SECONDS_PER_MINUTE {
        return count_of(seconds_ago, "second");
    }
    if seconds_ago < SECONDS_PER_HOUR {
        let minutes = (f64::from(seconds_ago) / f64::from(SECONDS_PER_MINUTE)).floor();
        return count_of(minutes as i32, "minute");
    }
    if seconds_ago < SECONDS_PER_DAY {
        let hours = (f64::from(seconds_ago) / f64::from(SECONDS_PER_HOUR)).floor();
        return count_of(hours as i32, "hour");
    }
    let days = (f64::from(seconds_ago) / f64::from(SECONDS_PER_DAY)).floor();
    count_of(days as i32, "day")
}

pub struct Timeline10 {
    key: Key,
}

component!(Timeline10);
ndekoui_gpui::default_new!(Timeline10);

#[allow(dead_code)]
impl Timeline10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Activity"),
            )
            .child(Timeline::new().children(ITEMS.iter().map(|item| {
                let action = action_of(item.action);
                TimelineItem::new()
                    .key(item.id.to_string())
                    .look(Look::new().flex_row().items_center().gap_3().m_0().py_2p5())
                    .step(item.id)
                    .child(
                        (action.icon)
                            .draw()
                            .look(Look::new().text_color(theme().muted_foreground).size_4())
                            .into_any_element(),
                    )
                    .child(Avatar::new().look(Look::new().size_6()).seed(item.user))
                    .child(
                        TimelineContent::new()
                            .look(Look::new().text_color(theme().foreground))
                            .child(
                                html::anchor()
                                    .look(cn([
                                        link_look(),
                                        Look::new().font_weight(FontWeight::MEDIUM),
                                    ]))
                                    .href("#")
                                    .child(item.user),
                            )
                            .child(" ")
                            .child(action.text)
                            .child(" ")
                            .child(
                                html::anchor()
                                    .look(cn([
                                        link_look(),
                                        Look::new().text_color(theme().muted_foreground),
                                    ]))
                                    .href("#")
                                    .child(relative_time_of(item.seconds_ago)),
                            ),
                    )
                    .into_any_element()
            })))
    }
}
