use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    BookmarkIcon, CheckIcon, ChevronDownIcon, ChevronUpIcon, CircleAlertIcon, CircleCheckIcon,
    CircleDashedIcon, CircleIcon, EclipseIcon, EyeIcon, Icon, MinusIcon, TriangleAlertIcon,
    ZapIcon,
};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy)]
pub struct Meta {
    pub label: &'static str,
    pub color: &'static str,
    pub icon: Icon,
}

impl PartialEq for Meta {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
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

pub fn status_id_of(value: &str) -> Option<StatusId> {
    let mut statuses = STATUS_ORDER.into_iter();
    statuses.find(|status| status.value() == value)
}

pub fn priority_id_of(value: &str) -> Option<PriorityId> {
    let mut priorities = PRIORITY_ORDER.into_iter();
    priorities.find(|priority| priority.value() == value)
}

pub fn icon_view(icon: Icon, look: Look, stroke_width: f64) -> AnyElement {
    icon.draw()
        .look(look)
        .stroke_width(stroke_width as f32)
        .into_any_element()
}

fn gem_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .flex()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
}

pub struct IssueTypeGem {
    key: Key,
    issue_type: IssueType,
    look: Option<Look>,
}

component!(IssueTypeGem);

#[allow(dead_code)]
impl IssueTypeGem {
    #[track_caller]
    pub fn new(issue_type: IssueType) -> Self {
        Self {
            key: Key::here(),
            issue_type,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for IssueTypeGem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            issue_type, look, ..
        } = self;

        let meta = issue_type_meta_of(issue_type);
        let gem_style = Look::new().var("gem", css_color(meta.color));
        let caller_looks = look.unwrap_or_default();
        let looks = cn([gem_look(), caller_looks]);
        div()
            .look(cn([gem_style, looks]))
            .child(icon_view(meta.icon, Look::new().size_2p5(), 2.75))
            .child(div().look(Look::new().sr_only()).child(meta.label))
    }
}

pub struct MetaGlyph {
    key: Key,
    meta: Meta,
    look: Look,
}

component!(MetaGlyph);

#[allow(dead_code)]
impl MetaGlyph {
    #[track_caller]
    pub fn new(meta: Meta) -> Self {
        Self {
            key: Key::here(),
            meta,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MetaGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = css_color(self.meta.color);
        let glyph = Look::new().size(rems(0.875)).flex_shrink_0();
        let look = cn([glyph, self.look, Look::new().text_color(color)]);
        self.meta.icon.draw().stroke_width(2.25).look(look)
    }
}
