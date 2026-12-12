use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BookmarkIcon, CheckIcon, ChevronDownIcon, ChevronUpIcon, CircleAlertIcon, CircleCheckIcon,
    CircleDashedIcon, CircleIcon, EclipseIcon, EyeIcon, Icon, IconProps, MinusIcon,
    TriangleAlertIcon, ZapIcon,
};

/// How a status, a priority or an issue type reads and looks.
#[derive(Clone, Copy)]
pub struct Meta {
    pub label: &'static str,
    pub color: &'static str,
    pub icon: Icon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

impl StatusId {
    pub fn value(self) -> &'static str {
        match self {
            StatusId::Backlog => "backlog",
            StatusId::Todo => "todo",
            StatusId::InProgress => "in-progress",
            StatusId::InReview => "in-review",
            StatusId::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PriorityId {
    Urgent,
    High,
    Medium,
    Low,
}

impl PriorityId {
    pub fn value(self) -> &'static str {
        match self {
            PriorityId::Urgent => "urgent",
            PriorityId::High => "high",
            PriorityId::Medium => "medium",
            PriorityId::Low => "low",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IssueType {
    Task,
    Bug,
    Story,
    Epic,
}

pub const STATUS_ORDER: [StatusId; 5] = [
    StatusId::Backlog,
    StatusId::Todo,
    StatusId::InProgress,
    StatusId::InReview,
    StatusId::Done,
];

pub const PRIORITY_ORDER: [PriorityId; 4] = [
    PriorityId::Urgent,
    PriorityId::High,
    PriorityId::Medium,
    PriorityId::Low,
];

pub fn status_meta_of(status: StatusId) -> Meta {
    match status {
        StatusId::Backlog => Meta {
            label: "Backlog",
            color: "var(--muted-foreground)",
            icon: CircleDashedIcon,
        },
        StatusId::Todo => Meta {
            label: "Todo",
            color: "var(--info)",
            icon: CircleIcon,
        },
        StatusId::InProgress => Meta {
            label: "In progress",
            color: "var(--warning)",
            icon: EclipseIcon,
        },
        StatusId::InReview => Meta {
            label: "In review",
            color: "var(--primary)",
            icon: EyeIcon,
        },
        StatusId::Done => Meta {
            label: "Done",
            color: "var(--success)",
            icon: CircleCheckIcon,
        },
    }
}

pub fn priority_meta_of(priority: PriorityId) -> Meta {
    match priority {
        PriorityId::Urgent => Meta {
            label: "Urgent",
            color: "var(--destructive)",
            icon: TriangleAlertIcon,
        },
        PriorityId::High => Meta {
            label: "High",
            color: "var(--warning)",
            icon: ChevronUpIcon,
        },
        PriorityId::Medium => Meta {
            label: "Medium",
            color: "var(--info)",
            icon: MinusIcon,
        },
        PriorityId::Low => Meta {
            label: "Low",
            color: "var(--muted-foreground)",
            icon: ChevronDownIcon,
        },
    }
}

fn issue_type_meta_of(issue_type: IssueType) -> Meta {
    match issue_type {
        IssueType::Task => Meta {
            label: "Task",
            color: "var(--info)",
            icon: CheckIcon,
        },
        IssueType::Bug => Meta {
            label: "Bug",
            color: "var(--destructive)",
            icon: CircleAlertIcon,
        },
        IssueType::Story => Meta {
            label: "Story",
            color: "var(--success)",
            icon: BookmarkIcon,
        },
        IssueType::Epic => Meta {
            label: "Epic",
            color: "var(--primary)",
            icon: ZapIcon,
        },
    }
}

/// The status a menu value names, if any.
pub fn status_id_of(value: &str) -> Option<StatusId> {
    let mut statuses = STATUS_ORDER.into_iter();
    statuses.find(|status| status.value() == value)
}

/// The priority a toggle value names, if any.
pub fn priority_id_of(value: &str) -> Option<PriorityId> {
    let mut priorities = PRIORITY_ORDER.into_iter();
    priorities.find(|priority| priority.value() == value)
}

/// Draws a meta's icon with a class and a stroke width.
pub fn icon_view(icon: Icon, class: &str, stroke_width: f64) -> AnyView {
    let props = IconProps::builder()
        .class(class.to_string())
        .stroke_width(stroke_width)
        .build();
    icon(props)
}

const GEM: &str = "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[4px]";

/// The type of an issue on a small coloured plate.
#[component]
pub fn IssueTypeGem(
    issue_type: IssueType,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let meta = issue_type_meta_of(issue_type);
    let gem_style = format!("--gem:{}", meta.color);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[GEM, &caller_classes])
    };
    view! {
        <span style=gem_style class=classes>
            {icon_view(meta.icon, "size-2.5", 2.75)}
            <span class="sr-only">{meta.label}</span>
        </span>
    }
}

/// A meta's icon in its colour.
#[component]
pub fn MetaGlyph(meta: Meta, #[prop(optional)] class: &'static str) -> impl IntoView {
    let glyph_style = format!("color:{}", meta.color);
    let classes = cn(&["size-3.5 shrink-0", class]);
    let glyph = icon_view(meta.icon, &classes, 2.25);
    glyph.add_any_attr(custom_attribute("style", glyph_style))
}
