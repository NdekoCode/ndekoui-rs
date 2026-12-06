use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EyeIcon, PencilIcon, ShieldCheckIcon, UserIcon, UserPenIcon};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

/// The glyph on a role's tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleGlyph {
    User,
    UserPen,
    ShieldCheck,
    Eye,
    Pencil,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoleOption {
    pub value: &'static str,
    pub label: &'static str,
    pub line: &'static str,
    pub color: &'static str,
    pub glyph: RoleGlyph,
}

pub const TEAM_ROLES: [RoleOption; 3] = [
    RoleOption {
        value: "member",
        label: "Member",
        line: "Tracks time and works on tasks",
        color: "var(--info)",
        glyph: RoleGlyph::User,
    },
    RoleOption {
        value: "manager",
        label: "Manager",
        line: "Manages the team, its members and its tasks",
        color: "var(--success)",
        glyph: RoleGlyph::UserPen,
    },
    RoleOption {
        value: "admin",
        label: "Admin",
        line: "Manages the workspace and its settings",
        color: "var(--warning)",
        glyph: RoleGlyph::ShieldCheck,
    },
];

pub const ACCESS_LEVELS: [RoleOption; 3] = [
    RoleOption {
        value: "view",
        label: "Can view",
        line: "Reads tasks, files and comments",
        color: "var(--muted-foreground)",
        glyph: RoleGlyph::Eye,
    },
    RoleOption {
        value: "edit",
        label: "Can edit",
        line: "Also creates and changes tasks",
        color: "var(--info)",
        glyph: RoleGlyph::Pencil,
    },
    RoleOption {
        value: "manage",
        label: "Can manage",
        line: "Also shares the project and changes its settings",
        color: "var(--primary)",
        glyph: RoleGlyph::ShieldCheck,
    },
];

const TRIGGER: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground data-popup-open:bg-foreground/5 w-auto min-w-0 shrink-0 gap-1 border-transparent bg-transparent px-2 shadow-none ring-0 dark:bg-transparent";

const GLYPH: &str = "size-3.5 text-current";

fn item_label_of(option: &RoleOption) -> ItemLabel {
    ItemLabel::new(option.value, option.label)
}

fn item_labels_of(options: &[RoleOption]) -> Vec<ItemLabel> {
    let labels = options.iter().map(item_label_of);
    labels.collect()
}

/// The option whose value the select picked, if it is one of `options`.
fn option_of(options: &[RoleOption], next_value: Option<String>) -> Option<RoleOption> {
    let picked = next_value?;
    let mut candidates = options.iter();
    let found = candidates.find(|candidate| candidate.value == picked);
    found.copied()
}

fn glyph_of(glyph: RoleGlyph) -> Element {
    match glyph {
        RoleGlyph::User => rsx! {
            UserIcon { class: GLYPH }
        },
        RoleGlyph::UserPen => rsx! {
            UserPenIcon { class: GLYPH }
        },
        RoleGlyph::ShieldCheck => rsx! {
            ShieldCheckIcon { class: GLYPH }
        },
        RoleGlyph::Eye => rsx! {
            EyeIcon { class: GLYPH }
        },
        RoleGlyph::Pencil => rsx! {
            PencilIcon { class: GLYPH }
        },
    }
}

/// A compact role picker that fits in a field or at the end of a row; its
/// menu says what each role can do.
#[component]
pub fn RoleSelect(
    value: &'static str,
    #[props(into)] options: Vec<RoleOption>,
    on_value_change: EventHandler<&'static str>,
    /// Names the select for screen readers, since its trigger shows the
    /// value only.
    #[props(into)]
    label: String,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let items = item_labels_of(&options);
    let picked = Some(value.to_string());
    let choices = options.clone();
    let change_value = move |next_value: Option<String>| {
        let option = option_of(&choices, next_value);
        if let Some(option) = option {
            on_value_change.call(option.value);
        }
    };
    let caller_classes = class.unwrap_or_default();
    let trigger_class = cn(&[TRIGGER, &caller_classes]);
    rsx! {
        Select {
            items,
            value: picked,
            disabled,
            on_value_change: change_value,
            SelectTrigger {
                size: ControlSize::Sm,
                aria_label: label,
                class: trigger_class,
                SelectValue {}
            }
            SelectContent { align: Align::End, class: "w-72",
                for option in options {
                    SelectItem {
                        key: "{option.value}",
                        value: option.value,
                        class: "h-auto py-1.5",
                        span {
                            style: format!("--chip:{}", option.color),
                            class: "chip-3d flex size-7 shrink-0 items-center justify-center rounded-md",
                            {glyph_of(option.glyph)}
                        }
                        span { class: "flex min-w-0 flex-col",
                            span { class: "text-foreground text-[13px] font-medium",
                                "{option.label}"
                            }
                            span { class: "text-muted-foreground truncate text-xs leading-snug",
                                "{option.line}"
                            }
                        }
                    }
                }
            }
        }
    }
}
