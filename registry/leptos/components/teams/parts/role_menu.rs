//! The role of a member as a menu.

use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, UserMinusIcon};
use ndekoui_leptos::position::Align;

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
    #[prop(into)] role: Signal<Role>,
    member_name: &'static str,
    #[prop(into)] on_change: Callback<Role>,
    #[prop(into, optional)] is_last_manager: Signal<bool>,
    #[prop(optional_no_strip)] on_remove: Option<Callback<()>>,
    #[prop(optional)] trigger: RoleTrigger,
) -> impl IntoView {
    let trigger_label = move || {
        let label = role_meta_of(role.get()).label;
        format!("Role of {member_name}: {label}. Change role")
    };
    let trigger_style = move || trigger_style_of(trigger, role.get());
    let role_value = Signal::derive(move || role_value_of(role.get()).to_string());
    let change_role = move |value: String| {
        let Some(picked) = role_of_value(&value) else {
            return;
        };
        on_change.run(picked);
    };
    let options = move || {
        ROLE_ORDER
            .into_iter()
            .map(|option| {
                let meta = role_meta_of(option);
                let is_locked =
                    Signal::derive(move || is_locked_option(option, is_last_manager.get()));
                view! {
                    <DropdownMenuRadioItem
                        value=role_value_of(option)
                        disabled=is_locked
                        close_on_click=true
                        class="h-auto items-start py-2"
                    >
                        <span class="flex flex-col gap-0.5">
                            <span>{meta.label}</span>
                            <span class="text-muted-foreground text-xs">{meta.description}</span>
                        </span>
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    let last_manager_note = move || {
        is_last_manager.get().then(|| {
            view! {
                <p class="text-muted-foreground px-2 pt-1 pb-1.5 text-xs">
                    "A team keeps at least one manager. Make someone else a manager first"
                </p>
            }
        })
    };
    let removal = move || {
        on_remove.map(|remove| {
            view! {
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    on_click=move |_| remove.run(())
                >
                    <UserMinusIcon />
                    "Remove from team"
                </DropdownMenuItem>
            }
        })
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                attr:aria-label=trigger_label
                attr:style=trigger_style
                class=trigger_class_of(trigger)
            >
                <MorphLabel value=role_value>{move || role_meta_of(role.get()).label}</MorphLabel>
                <ChevronDownIcon class="size-3.5 opacity-70" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-72">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Role of "{member_name}</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=role_value on_value_change=change_role>
                        {options}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
                {last_manager_note}
                {removal}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
