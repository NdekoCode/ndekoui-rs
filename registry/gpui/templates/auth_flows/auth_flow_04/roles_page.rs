use gpui::Empty;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;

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

struct PermissionRow {
    key: Key,
    console: Console,
    permission: Permission,
    role: String,
}

component!(PermissionRow);

impl PermissionRow {
    #[track_caller]
    pub fn new(console: Console, permission: Permission) -> Self {
        Self {
            key: Key::here(),
            console,
            permission,
            role: String::new(),
        }
    }

    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = role.into();
        self
    }
}

impl RenderOnce for PermissionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            console,
            permission,
            role,
            ..
        } = self;

        let is_locked = role == OWNER;
        let is_on = is_granted(&console.grants.read(), &role, permission.id);
        PanelRow::new()
            .lead(Empty.into_any_element())
            .title(permission.label)
            .line(permission.line)
            .child(
                Switch::new()
                    .aria_label(format!("{} for {role}", permission.label))
                    .checked(is_on)
                    .disabled(is_locked)
                    .on_checked_change(move |_: bool| {
                        console.toggle_grant(&role, permission.id, permission.label);
                    }),
            )
    }
}

pub struct RolesPage {
    key: Key,
    console: Console,
}

roots!(RolesPage);

#[allow(dead_code)]
impl RolesPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for RolesPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { console, .. } = self;

        let role = use_signal(window, cx, || ROLES[0].to_string());
        let count = role_count_of(&console.members.read(), &role.read());
        let is_owner = *role.read() == OWNER;
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        Segments::new()
                            .value(role())
                            .segments(segments_of())
                            .on_value_change({
                                let role = role.clone();
                                move |next: String| role.set(next)
                            })
                            .label("Role"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(people_line_of(count)),
                    ),
            )
            .child(
                RowPanel::new()
                    .label("Permissions")
                    .children(PERMISSIONS.into_iter().map(|permission| {
                        PermissionRow::new(console, permission)
                            .key(permission.id)
                            .role(role())
                    })),
            )
            .when(is_owner, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("The owner can always do everything."),
                )
            })
    }
}
