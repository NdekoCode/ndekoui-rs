use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpRightIcon, FileSpreadsheetIcon, FileTextIcon, Icon, IconProps};
use ndekoui_dioxus::motion::use_layout_slide;
use ndekoui_dioxus::use_prefers_reduced_motion;

use self::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};
use self::parts::copy_icon_button::CopyIconButton;
use self::parts::motion::travel_of;
use self::parts::people::{PEOPLE, Person, person_by_id};
use self::parts::person_avatar::{AvatarSize, PersonAvatar};
use self::parts::task_meta::{IssueType, IssueTypeGem, StatusId, icon_view, status_meta_of};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonVariant};
use crate::components::chip::Chip;
use crate::components::toggle::ToggleSize;
use crate::components::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Day {
    Today,
    Yesterday,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProjectTime {
    id: &'static str,
    name: &'static str,
    color: &'static str,
    minutes: u32,
}

struct Note {
    author_id: &'static str,
    is_private: bool,
    date: &'static str,
    text: &'static str,
}

struct MemberFile {
    name: &'static str,
    size: &'static str,
    icon: Icon,
}

const MEMBER: Person = PEOPLE[2];

const ATLAS: &str = "var(--primary)";

const BILLING: &str = "var(--info)";

const SUPPORT: &str = "var(--warning)";

const REVIEWS: &str = "var(--success)";

const TODAY: [ProjectTime; 4] = [
    ProjectTime {
        id: "atlas",
        name: "Atlas redesign",
        color: ATLAS,
        minutes: 150,
    },
    ProjectTime {
        id: "billing",
        name: "Billing API",
        color: BILLING,
        minutes: 95,
    },
    ProjectTime {
        id: "support",
        name: "Support",
        color: SUPPORT,
        minutes: 40,
    },
    ProjectTime {
        id: "reviews",
        name: "Code reviews",
        color: REVIEWS,
        minutes: 25,
    },
];

const YESTERDAY: [ProjectTime; 4] = [
    ProjectTime {
        id: "atlas",
        name: "Atlas redesign",
        color: ATLAS,
        minutes: 75,
    },
    ProjectTime {
        id: "billing",
        name: "Billing API",
        color: BILLING,
        minutes: 230,
    },
    ProjectTime {
        id: "support",
        name: "Support",
        color: SUPPORT,
        minutes: 60,
    },
    ProjectTime {
        id: "reviews",
        name: "Code reviews",
        color: REVIEWS,
        minutes: 45,
    },
];

const NOTES: [Note; 2] = [
    Note {
        author_id: "lucas",
        is_private: true,
        date: "Oct 28",
        text: "Wants to lead the accessibility review next quarter.",
    },
    Note {
        author_id: "hana",
        is_private: false,
        date: "Oct 14",
        text: "Owns the date picker and the chart components.",
    },
];

const FILES: [MemberFile; 2] = [
    MemberFile {
        name: "Onboarding plan.pdf",
        size: "1.4 MB",
        icon: FileTextIcon,
    },
    MemberFile {
        name: "Time off 2026.csv",
        size: "12 KB",
        icon: FileSpreadsheetIcon,
    },
];

const DAY_INDICATOR: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09]";

const STATUS_CHIP: &str =
    "chip-3d ml-auto inline-flex h-5 items-center gap-1 rounded-md px-1.5 font-medium";

fn projects_of(day: Day) -> Vec<ProjectTime> {
    if day == Day::Yesterday {
        return YESTERDAY.to_vec();
    }
    TODAY.to_vec()
}

fn day_of(value: &str) -> Option<Day> {
    match value {
        "today" => Some(Day::Today),
        "yesterday" => Some(Day::Yesterday),
        _ => None,
    }
}

fn day_value_of(day: Day) -> &'static str {
    match day {
        Day::Today => "today",
        Day::Yesterday => "yesterday",
    }
}

fn duration_of(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

fn total_of(projects: &[ProjectTime]) -> u32 {
    let minutes = projects.iter().map(|project| project.minutes);
    minutes.sum()
}

fn share_of(minutes: u32, total: u32) -> f64 {
    let hundreds = f64::from(minutes * 100);
    let share = hundreds / f64::from(total);
    share.round()
}

fn segment_style_at(projects: &[ProjectTime], index: usize) -> String {
    let Some(project) = projects.get(index) else {
        return String::new();
    };
    format!(
        "flex-grow:{};background-color:{};border-radius:3px",
        project.minutes, project.color
    )
}

/// How a note's badge reads and looks.
#[derive(Clone, Copy)]
struct NoteBadge {
    label: &'static str,
    variant: BadgeVariant,
    class: &'static str,
}

fn note_badge_of(is_private: bool) -> NoteBadge {
    if is_private {
        return NoteBadge {
            label: "Private",
            variant: BadgeVariant::Secondary,
            class: "text-muted-foreground",
        };
    }
    NoteBadge {
        label: "Team",
        variant: BadgeVariant::Info,
        class: "",
    }
}

fn author_name_of(author_id: &str) -> &'static str {
    let author = person_by_id(author_id);
    author.map(|person| person.name).unwrap_or_default()
}

fn file_glyph_of(icon: Icon) -> Element {
    let props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };
    icon(props)
}

#[component]
fn DetailRow(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "grid min-h-8 grid-cols-[5.5rem_1fr] items-center gap-2 text-[13px]",
            span { class: "text-muted-foreground", "{label}" }
            div { class: "flex min-w-0 items-center gap-1", {children} }
        }
    }
}

#[component]
fn DayTime() -> Element {
    let mut day = use_signal(|| Day::Today);
    let should_reduce_motion = use_prefers_reduced_motion();
    let shown_day = day();
    let projects = projects_of(shown_day);
    let total = total_of(&projects);
    let slide = use_layout_slide();
    let layout = day_value_of(shown_day);
    // Before the page draws the new day, so the slide reads where the
    // segments stood.
    slide.follow(layout, &travel_of(false), should_reduce_motion());
    let value = vec![layout.to_string()];
    let change_day = move |values: Vec<String>| {
        let first = values.first();
        let next_day = first.and_then(|value| day_of(value));
        if let Some(next_day) = next_day {
            day.set(next_day);
        }
    };
    rsx! {
        section { "aria-label": "Time by project", class: "flex flex-col gap-3",
            div { class: "flex items-center gap-2",
                h3 { class: "text-sm font-medium", "Time" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{duration_of(total)}" }
                ToggleGroup {
                    value,
                    on_value_change: change_day,
                    travel: true,
                    size: ToggleSize::Sm,
                    aria_label: "Day",
                    class: "bg-foreground/[0.05] ml-auto rounded-lg p-0.5",
                    indicator_class: DAY_INDICATOR,
                    ToggleGroupItem { value: "today", class: "h-6 px-2 text-xs", "Today" }
                    ToggleGroupItem { value: "yesterday", class: "h-6 px-2 text-xs", "Yesterday" }
                }
            }
            div {
                "aria-hidden": "true",
                class: "flex h-2.5 w-full gap-0.5",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for (index, project) in projects.iter().enumerate() {
                    span {
                        key: "{project.id}",
                        style: segment_style_at(&projects, index),
                        class: "block h-full basis-0",
                    }
                }
            }
            ul { class: "flex flex-col gap-1.5",
                for project in projects.iter() {
                    li {
                        key: "{project.id}",
                        class: "flex items-center gap-2 text-xs",
                        span {
                            "aria-hidden": "true",
                            style: "background-color:{project.color}",
                            class: "size-2 shrink-0 rounded-[3px]",
                        }
                        span { class: "min-w-0 flex-1 truncate", "{project.name}" }
                        span { class: "text-muted-foreground tabular-nums",
                            "{duration_of(project.minutes)}"
                        }
                        span { class: "w-9 text-right font-medium tabular-nums",
                            "{share_of(project.minutes, total)}%"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MemberProfile() -> Element {
    let status = status_meta_of(StatusId::InReview);
    let status_style = format!("--chip:{}", status.color);
    let copy_label = format!("Copy {}", MEMBER.email);
    rsx! {
        div { class: "flex flex-col gap-6 p-5",
            div { class: "flex items-start gap-3",
                PersonAvatar {
                    person: MEMBER,
                    size: AvatarSize::Lg,
                    presence: MEMBER.presence,
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-1",
                    AsideTitle { "{MEMBER.name}" }
                    AsideDescription { class: "flex items-center gap-1.5",
                        "{MEMBER.title}"
                        Chip { color: "var(--success)", "Manager" }
                    }
                }
                AsideCloseButton { label: "Close profile", class: "-mt-1 -mr-2" }
            }
            div { class: "flex flex-col gap-0.5",
                DetailRow { label: "E-mail",
                    span { class: "truncate", "{MEMBER.email}" }
                    CopyIconButton {
                        text: MEMBER.email,
                        label: copy_label,
                        announcement: "E-mail address copied",
                    }
                }
                DetailRow { label: "Local time",
                    span { class: "tabular-nums", "16:20" }
                    span { class: "text-muted-foreground text-xs", "UTC+1, 1 h ahead of you" }
                }
                DetailRow { label: "Teams",
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground",
                        "Product"
                    }
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground",
                        "Platform"
                    }
                }
            }
            DayTime {}
            section { "aria-label": "Current task", class: "flex flex-col gap-2",
                h3 { class: "text-sm font-medium", "Working on" }
                div { class: "bg-foreground/[0.03] flex flex-col gap-1.5 rounded-xl px-3.5 py-3",
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        IssueTypeGem { issue_type: IssueType::Story }
                        span { class: "tabular-nums", "LAT-136" }
                        span { style: status_style, class: STATUS_CHIP,
                            {icon_view(status.icon, "size-3", 2.25)}
                            "{status.label}"
                        }
                    }
                    p { class: "text-[13px] font-medium", "Chart the hours of the week as day bars" }
                    p { class: "text-muted-foreground text-xs tabular-nums",
                        "1h 20m today, 3h 30m in total"
                    }
                }
            }
            section { "aria-label": "Notes", class: "flex flex-col gap-3",
                h3 { class: "text-sm font-medium", "Notes" }
                ul { class: "flex flex-col gap-3",
                    for note in NOTES.iter() {
                        li { key: "{note.date}", class: "flex flex-col gap-1",
                            p { class: "flex items-center gap-1.5 text-xs",
                                span { class: "font-medium", "{author_name_of(note.author_id)}" }
                                Badge {
                                    variant: note_badge_of(note.is_private).variant,
                                    class: note_badge_of(note.is_private).class,
                                    "{note_badge_of(note.is_private).label}"
                                }
                                span { class: "text-muted-foreground ml-auto", "{note.date}" }
                            }
                            p { class: "text-[13px] leading-5", "{note.text}" }
                        }
                    }
                }
            }
            section { "aria-label": "Files", class: "flex flex-col gap-2",
                h3 { class: "text-sm font-medium", "Files" }
                ul { class: "flex flex-col gap-2",
                    for file in FILES.iter() {
                        li {
                            key: "{file.name}",
                            class: "flex items-center gap-2.5",
                            span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                                {file_glyph_of(file.icon)}
                            }
                            span { class: "flex min-w-0 flex-col",
                                span { class: "truncate text-[13px] font-medium", "{file.name}" }
                                span { class: "text-muted-foreground text-xs", "{file.size}" }
                            }
                        }
                    }
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                href: "#",
                class: "self-start",
                "Open full profile"
                ArrowUpRightIcon {}
            }
        }
    }
}

fn member_profile(_: ()) -> Element {
    rsx! {
        MemberProfile {}
    }
}

/// A member's profile: details, time by project, the current task, notes
/// and files.
#[component]
pub fn Aside02() -> Element {
    rsx! {
        AsidePreview { trigger_label: "Open member profile", content: member_profile }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
