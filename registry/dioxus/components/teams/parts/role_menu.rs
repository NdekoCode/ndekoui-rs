//! The role of a member as a menu.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, UserMinusIcon};
use ndekoui_dioxus::position::Align;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

use super::morph_label::MorphLabel;
use super::people::{ROLE_ORDER, Role, role_meta_of, role_of_value, role_value_of};

/// How the trigger shows the role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RoleTrigger {
    #[default]
    Chip,
    Text,
}

const CHIP_TRIGGER: &str = "chip-3d inline-flex h-6 shrink-0 cursor-pointer items-center gap-1 rounded-md px-2 text-xs font-medium whitespace-nowrap outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

const TEXT_TRIGGER: &str = "inline-flex h-7 shrink-0 cursor-pointer items-center gap-1 rounded-md px-2 text-[13px] whitespace-nowrap text-muted-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/5 data-popup-open:text-foreground";

fn trigger_class_of(trigger: RoleTrigger) -> &'static str {
    if trigger == RoleTrigger::Chip {
        return CHIP_TRIGGER;
    }
    TEXT_TRIGGER
}

fn trigger_style_of(trigger: RoleTrigger, role: Role) -> Option<String> {
    if trigger != RoleTrigger::Chip {
        return None;
    }
    let color = role_meta_of(role).color;
    Some(format!("--chip:{color}"))
}

fn is_locked_option(option: Role, is_last_manager: bool) -> bool {
    let leaves_manager_role = option != Role::Manager;
    is_last_manager && leaves_manager_role
}

/// The role of a member as a menu: the trigger shows it, the rows explain
/// each one. The only manager of a team cannot step down, and `on_remove`
/// adds Remove from team at the end.
#[component]
pub fn RoleMenu(
    role: Role,
    member_name: &'static str,
    on_change: EventHandler<Role>,
    #[props(default)] is_last_manager: bool,
    on_remove: Option<EventHandler<()>>,
    #[props(default)] trigger: RoleTrigger,
) -> Element {
    let meta = role_meta_of(role);
    let trigger_label = format!("Role of {member_name}: {}. Change role", meta.label);
    let trigger_style = trigger_style_of(trigger, role);
    let role_value = role_value_of(role);
    let change_role = move |value: String| {
        let Some(picked) = role_of_value(&value) else {
            return;
        };
        on_change.call(picked);
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                aria_label: trigger_label,
                style: trigger_style,
                class: trigger_class_of(trigger),
                MorphLabel { value: role_value, "{meta.label}" }
                ChevronDownIcon { class: "size-3.5 opacity-70" }
            }
            DropdownMenuContent { align: Align::End, class: "w-72",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Role of {member_name}" }
                    DropdownMenuRadioGroup { value: role_value, on_value_change: change_role,
                        for option in ROLE_ORDER {
                            DropdownMenuRadioItem {
                                key: "{role_value_of(option)}",
                                value: role_value_of(option),
                                disabled: is_locked_option(option, is_last_manager),
                                close_on_click: true,
                                class: "h-auto items-start py-2",
                                span { class: "flex flex-col gap-0.5",
                                    span { "{role_meta_of(option).label}" }
                                    span { class: "text-muted-foreground text-xs",
                                        "{role_meta_of(option).description}"
                                    }
                                }
                            }
                        }
                    }
                }
                if is_last_manager {
                    p { class: "text-muted-foreground px-2 pt-1 pb-1.5 text-xs",
                        "A team keeps at least one manager. Make someone else a manager first"
                    }
                }
                if let Some(remove) = on_remove {
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        onclick: move |_| remove.call(()),
                        UserMinusIcon {}
                        "Remove from team"
                    }
                }
            }
        }
    }
}
