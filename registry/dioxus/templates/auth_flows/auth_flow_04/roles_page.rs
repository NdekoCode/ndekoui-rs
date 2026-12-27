use dioxus::prelude::*;

use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

use super::console::Console;
use super::data::{
    OWNER, PERMISSIONS, Permission, ROLE_FILTERS, ROLES, is_granted, people_line_of, role_count_of,
};
use super::panel::{PanelRow, RowPanel};

fn segments_of() -> Vec<Segment> {
    let roles = ROLE_FILTERS.iter().skip(1);
    let segments = roles.map(|role| Segment::new(*role, *role));
    segments.collect()
}

#[component]
fn PermissionRow(console: Console, permission: Permission, role: String) -> Element {
    let is_locked = role == OWNER;
    let is_on = is_granted(&console.grants.read(), &role, permission.id);
    rsx! {
        PanelRow {
            lead: rsx! {},
            title: permission.label,
            line: permission.line,
            Switch {
                aria_label: "{permission.label} for {role}",
                checked: is_on,
                disabled: is_locked,
                on_checked_change: move |_: bool| {
                    console.toggle_grant(&role, permission.id, permission.label);
                },
            }
        }
    }
}

#[component]
pub fn RolesPage(console: Console) -> Element {
    let mut role = use_signal(|| ROLES[0].to_string());
    let count = role_count_of(&console.members.read(), &role.read());
    let is_owner = *role.read() == OWNER;
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-3",
            Segments {
                value: role(),
                segments: segments_of(),
                on_value_change: move |next: String| role.set(next),
                label: "Role",
            }
            p { aria_live: "polite", class: "text-muted-foreground text-xs", {people_line_of(count)} }
        }
        RowPanel { label: "Permissions",
            for permission in PERMISSIONS {
                PermissionRow { key: "{permission.id}", console, permission, role: role() }
            }
        }
        if is_owner {
            p { class: "text-muted-foreground text-xs", "The owner can always do everything." }
        }
    }
}
