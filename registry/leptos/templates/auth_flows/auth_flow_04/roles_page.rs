use leptos::prelude::*;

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
fn PermissionRow(
    console: Console,
    permission: Permission,
    role: RwSignal<String>,
) -> impl IntoView {
    let is_locked = Signal::derive(move || role.with(|role| role == OWNER));
    let is_on = Signal::derive(move || {
        let grants = console.grants.get();
        is_granted(&grants, &role.get(), permission.id)
    });
    let toggle = move |_: bool| {
        let role = role.get_untracked();
        console.toggle_grant(&role, permission.id, permission.label);
    };
    view! {
        <PanelRow title=permission.label line=permission.line>
            <Switch
                attr:aria-label=move || format!("{} for {}", permission.label, role.get())
                checked=is_on
                disabled=is_locked
                on_checked_change=toggle
            />
        </PanelRow>
    }
}

#[component]
pub fn RolesPage(console: Console) -> impl IntoView {
    let role = RwSignal::new(ROLES[0].to_string());
    let people_line = move || {
        let members = console.members.get();
        let count = role_count_of(&members, &role.get());
        people_line_of(count)
    };
    let owner_note = move || {
        let is_owner = role.with(|role| role == OWNER);
        is_owner.then(|| {
            view! {
                <p class="text-muted-foreground text-xs">"The owner can always do everything."</p>
            }
        })
    };
    let rows = PERMISSIONS.map(|permission| {
        view! { <PermissionRow console=console permission=permission role=role /> }
    });
    view! {
        <div class="flex flex-wrap items-center justify-between gap-3">
            <Segments
                value=role
                segments=segments_of()
                on_value_change=move |next: String| role.set(next)
                label="Role"
            />
            <p aria-live="polite" class="text-muted-foreground text-xs">
                {people_line}
            </p>
        </div>
        <RowPanel label="Permissions">{rows.collect_view()}</RowPanel>
        {owner_note}
    }
}
