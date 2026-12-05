use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BookOpenIcon, Icon, IconProps, MessageCircleIcon, PencilIcon, PlusIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::timeline::{Timeline, TimelineContent, TimelineItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionType {
    Post,
    Reply,
    Edit,
    Create,
}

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

const LINK: &str = "rounded-sm hover:underline focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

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

fn item_of(item: &'static Activity) -> impl IntoView + use<> {
    let action = action_of(item.action);
    let number_value = item.id;
    let glyph = (action.icon)(
        IconProps::builder()
            .class("text-muted-foreground size-4")
            .build(),
    );
    let seed = item.user;
    let class = cn(&[LINK, "font-medium"]);
    let text = item.user;
    let text_2 = action.text;
    let class_2 = cn(&[LINK, "text-muted-foreground"]);
    let text_3 = relative_time_of(item.seconds_ago);
    view! {
        <TimelineItem step=number_value class="m-0! flex-row items-center gap-3 py-2.5!">
            {glyph}
            <Avatar class="size-6" seed=seed />
            <TimelineContent class="text-foreground">
                <a href="#" class=class>{text}</a>
                {" "}
                {text_2}
                {" "}
                <a href="#" class=class_2>{text_3}</a>
            </TimelineContent>
        </TimelineItem>
    }
}

/// Who did what and how long ago, with an icon per action.
#[component]
pub fn Timeline10() -> impl IntoView {
    let items = move || {
        let items = ITEMS.iter().map(item_of);
        items.collect_view()
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <div class="text-muted-foreground text-xs font-medium">"Activity"</div>
            <Timeline>{items}</Timeline>
        </div>
    }
}
