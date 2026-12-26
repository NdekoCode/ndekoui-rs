#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{Icon, IconProps};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

pub const ROW: &str = "flex min-h-14 items-center gap-3 px-4 py-2.5 sm:px-5";

pub const ENTER: &str = "transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0 motion-reduce:starting:translate-y-0";

pub const ICON_TILE: &str = "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg [&>svg]:size-4";

pub const PANEL_FOOT: &str = "bg-foreground/[0.025] text-muted-foreground flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-3 text-xs sm:px-5";

pub const NOTE: &str =
    "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs text-pretty";

const PANEL: &str = "bg-card hairline-ring ring-border flex w-full flex-col overflow-hidden rounded-xl text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROLE_TRIGGER: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground data-popup-open:bg-foreground/5 w-auto min-w-0 shrink-0 gap-1 border-transparent bg-transparent px-2 shadow-none ring-0 dark:bg-transparent";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrgRole {
    Owner,
    Admin,
    Member,
    Viewer,
}

pub const ASSIGNABLE_ROLES: [OrgRole; 3] = [OrgRole::Admin, OrgRole::Member, OrgRole::Viewer];

impl OrgRole {
    pub fn value(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Member => "member",
            Self::Viewer => "viewer",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Owner => "Owner",
            Self::Admin => "Admin",
            Self::Member => "Member",
            Self::Viewer => "Viewer",
        }
    }

    pub fn line(self) -> &'static str {
        match self {
            Self::Owner => "Everything, billing and deletion included",
            Self::Admin => "Manages people and settings",
            Self::Member => "Creates and edits projects",
            Self::Viewer => "Reads and comments",
        }
    }
}

fn role_items() -> Vec<ItemLabel> {
    ASSIGNABLE_ROLES
        .iter()
        .map(|role| ItemLabel::new(role.value(), role.label()))
        .collect()
}

fn role_from(value: Option<String>) -> Option<OrgRole> {
    let picked = value?;
    let mut roles = ASSIGNABLE_ROLES.iter();
    let found = roles.find(|role| role.value() == picked);
    found.copied()
}

pub fn is_email(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let has_local = !local.is_empty();
    let has_one_at = !domain.contains('@');
    let has_dot = domain.contains('.');
    let has_clean_edges = !domain.starts_with('.') && !domain.ends_with('.');
    let is_domain = has_one_at && has_dot && has_clean_edges;
    has_local && is_domain
}

pub fn email_problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter an email".to_string());
    }
    if !is_email(trimmed) {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

pub fn slug_of(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    let words = lower.split(|character: char| !character.is_ascii_alphanumeric());
    let filled: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    filled.join("-")
}

pub fn glyph(icon: Icon, class: &'static str) -> Element {
    icon(IconProps {
        class: Some(class.to_string()),
        ..Default::default()
    })
}

#[component]
pub fn AccountPanel(
    #[props(into)] title: String,
    #[props(into)] line: String,
    action: Option<Element>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[PANEL, &caller_classes]);
    rsx! {
        section { "aria-label": "{title}", class: classes,
            header { class: "flex flex-wrap items-start justify-between gap-x-4 gap-y-3 px-4 pt-4 pb-3 sm:px-5",
                div { class: "flex min-w-0 flex-1 basis-56 flex-col gap-0.5",
                    h2 { class: "text-sm font-medium text-balance", "{title}" }
                    p { class: "text-muted-foreground text-xs text-pretty", "{line}" }
                }
                {action}
            }
            {children}
        }
    }
}

#[component]
pub fn RowText(#[props(into)] title: String, #[props(into)] line: String) -> Element {
    rsx! {
        span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
            span { class: "truncate text-[13px] leading-tight font-medium", "{title}" }
            span { class: "text-muted-foreground text-xs leading-snug text-pretty [overflow-wrap:anywhere]",
                "{line}"
            }
        }
    }
}

#[component]
pub fn RoleSelect(
    value: OrgRole,
    on_value_change: EventHandler<OrgRole>,
    #[props(into)] label: String,
    #[props(default)] disabled: bool,
) -> Element {
    let picked = Some(value.value().to_string());
    let change_value = move |next_value: Option<String>| {
        let role = role_from(next_value);
        if let Some(role) = role {
            on_value_change.call(role);
        }
    };
    rsx! {
        Select {
            items: role_items(),
            value: picked,
            disabled,
            on_value_change: change_value,
            SelectTrigger {
                size: ControlSize::Sm,
                aria_label: label,
                class: ROLE_TRIGGER,
                SelectValue {}
            }
            SelectContent { align: Align::End, class: "w-60",
                for role in ASSIGNABLE_ROLES {
                    SelectItem {
                        key: "{role.value()}",
                        value: role.value(),
                        class: "h-auto py-1.5",
                        span { class: "flex min-w-0 flex-col",
                            span { class: "text-foreground text-[13px] font-medium",
                                {role.label()}
                            }
                            span { class: "text-muted-foreground truncate text-xs leading-snug",
                                {role.line()}
                            }
                        }
                    }
                }
            }
        }
    }
}
