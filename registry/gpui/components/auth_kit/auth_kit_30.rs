use gpui::ClickEvent;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CheckIcon, LockIcon, MinusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::auth_kit::parts::account_kit::{AccountPanel, panel_foot_look};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::segments::{Segment, Segments};

const ROLES: [&str; 4] = ["Owner", "Admin", "Member", "Viewer"];

const ROLE_COUNT: usize = ROLES.len();

const OWNER: usize = 0;

fn grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Fr(1.0), Track::Rem(3.5)])
        .items_center()
        .sm(|look| {
            look.grid_columns(&[
                Track::Fr(1.0),
                Track::Rem(4.75),
                Track::Rem(4.75),
                Track::Rem(4.75),
                Track::Rem(4.75),
            ])
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Permission {
    group: &'static str,
    title: &'static str,
    line: &'static str,
    needs: Option<usize>,
}

const PERMISSIONS: [Permission; 8] = [
    Permission {
        group: "Projects",
        title: "See projects",
        line: "Open every project that is not private",
        needs: None,
    },
    Permission {
        group: "Projects",
        title: "Edit projects",
        line: "Create, rename and change content",
        needs: Some(0),
    },
    Permission {
        group: "Projects",
        title: "Delete projects",
        line: "Deleted projects stay 30 days in the bin",
        needs: Some(1),
    },
    Permission {
        group: "People",
        title: "See members",
        line: "Names, emails and roles",
        needs: None,
    },
    Permission {
        group: "People",
        title: "Invite and remove",
        line: "Anyone except the owner",
        needs: Some(3),
    },
    Permission {
        group: "Organisation",
        title: "Read the audit log",
        line: "Who did what, for the last 90 days",
        needs: None,
    },
    Permission {
        group: "Organisation",
        title: "Manage sign in",
        line: "Single sign-on, domains and two-factor",
        needs: Some(5),
    },
    Permission {
        group: "Organisation",
        title: "Manage billing",
        line: "Plan, card and invoices",
        needs: None,
    },
];

type Grants = [[bool; ROLE_COUNT]; PERMISSIONS.len()];

const DEFAULTS: Grants = [
    [true, true, true, true],
    [true, true, true, false],
    [true, true, false, false],
    [true, true, true, true],
    [true, true, false, false],
    [true, true, false, false],
    [true, true, false, false],
    [true, false, false, false],
];

fn starts_group(index: usize) -> bool {
    if index == 0 {
        return true;
    }
    PERMISSIONS[index].group != PERMISSIONS[index - 1].group
}

fn granted(grants: Grants, permission: usize, role: usize) -> Grants {
    let mut next = grants;
    let mut current = Some(permission);
    while let Some(index) = current {
        next[index][role] = true;
        current = PERMISSIONS[index].needs;
    }
    next
}

fn revoked(grants: Grants, permission: usize, role: usize) -> Grants {
    let mut next = grants;
    next[permission][role] = false;
    for (index, candidate) in PERMISSIONS.iter().enumerate() {
        let is_orphan = candidate.needs.is_some_and(|needed| !next[needed][role]);
        if is_orphan {
            next[index][role] = false;
        }
    }
    next
}

fn changed(grants: Grants, permission: usize, role: usize, is_on: bool) -> Grants {
    if is_on {
        return granted(grants, permission, role);
    }
    revoked(grants, permission, role)
}

fn change_count_of(grants: &Grants, saved: &Grants) -> usize {
    let current = grants.iter().flatten();
    let before = saved.iter().flatten();
    let pairs = current.zip(before);
    pairs.filter(|(now, then)| now != then).count()
}

fn cell_look_of(role: usize, picked: usize) -> Look {
    if role == picked {
        return Look::new()
            .flex()
            .min_h_11()
            .items_center()
            .justify_center();
    }
    Look::new()
        .hidden()
        .min_h_11()
        .items_center()
        .justify_center()
        .sm(|look| look.flex())
}

fn segments() -> Vec<Segment> {
    ROLES
        .iter()
        .map(|role| Segment::new(*role, *role))
        .collect()
}

fn role_index_of(name: &str) -> usize {
    let index = ROLES.iter().position(|role| *role == name);
    index.unwrap_or(OWNER)
}

fn checkbox_label_of(permission: usize, role: usize) -> String {
    format!("{}: {}", ROLES[role], PERMISSIONS[permission].title)
}

fn needs_line_of(permission: Permission) -> String {
    let Some(needed) = permission.needs else {
        return permission.line.to_string();
    };
    let needed_title = PERMISSIONS[needed].title.to_lowercase();
    format!("{}. Needs {needed_title}", permission.line)
}

struct PermissionRow {
    key: Key,
    index: usize,
    grants: Grants,
    picked: usize,
    on_change: EventHandler<(usize, usize, bool)>,
}

roots!(PermissionRow);

impl PermissionRow {
    #[track_caller]
    pub fn new(grants: Grants) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            grants,
            picked: 0,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn picked(mut self, picked: usize) -> Self {
        self.picked = picked;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn((usize, usize, bool)) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderRoots for PermissionRow {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            index,
            grants,
            picked,
            on_change,
            ..
        } = self;

        let permission = PERMISSIONS[index];
        Roots::new()
            .when(starts_group(index), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_4()
                                .pt_4()
                                .pb_1()
                                .text_xs()
                                .line_height(rems(1.0))
                                .font_weight(FontWeight::MEDIUM)
                                .sm(|look| look.px_5()),
                        )
                        .child(permission.group),
                )
            })
            .child(
                div()
                    .look(cn([
                        grid_look(),
                        Look::new()
                            .px_4()
                            .transition(Moves::COLORS, 150, Curve::Default)
                            .hover(|look| look.bg(theme().foreground.opacity(0.02)))
                            .sm(|look| look.px_5()),
                    ]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .gap_0p5()
                                    .py_2()
                                    .pr_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(permission.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(needs_line_of(permission)),
                            ),
                    )
                    .children((0..ROLE_COUNT).map(|role| {
                        div()
                            .id(role)
                            .look(cell_look_of(role, picked))
                            .map(|parent| {
                                if role == OWNER {
                                    return parent
                                        .child(
                                            CheckIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .size_4(),
                                            ),
                                        )
                                        .child(
                                            div().look(Look::new().sr_only()).child("Always on"),
                                        );
                                }
                                parent.child(
                                    Checkbox::new()
                                        .aria_label(checkbox_label_of(index, role))
                                        .checked(grants[index][role])
                                        .on_checked_change({
                                            let index = index.clone();
                                            let on_change = on_change.clone();
                                            move |is_on: bool| on_change.call((index, role, is_on))
                                        }),
                                )
                            })
                    })),
            )
    }
}

pub struct AuthKit30 {
    key: Key,
}

component!(AuthKit30);
ndekoui_gpui::default_new!(AuthKit30);

#[allow(dead_code)]
impl AuthKit30 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit30 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let saved = use_signal(window, cx, || DEFAULTS);
        let grants = use_signal(window, cx, || DEFAULTS);
        let picked = use_signal(window, cx, || 1_usize);
        let change_count = change_count_of(&grants.read(), &saved.read());
        let has_changes = change_count > 0;
        let change = {
            let grants = grants.clone();
            move |(permission, role, is_on): (usize, usize, bool)| {
                let current = *grants.peek();
                grants.set(changed(current, permission, role, is_on));
            }
        };
        let save = {
            let grants = grants.clone();
            let saved = saved.clone();
            move |_: ClickEvent| {
                let current = *grants.peek();
                saved.set(current);
                toast::success("Permissions saved", ToastOptions::new());
            }
        };
        let discard = {
            let grants = grants.clone();
            move |_: ClickEvent| {
                let before = *saved.peek();
                grants.set(before);
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(48.0)))
            .title("Roles and permissions")
            .line("What each role can do in Fernhollow")
            .child(
                div()
                    .look(Look::new().px_4().pb_1().sm(|look| look.hidden()))
                    .child(
                        Segments::new()
                            .value(ROLES[picked()])
                            .segments(segments())
                            .label("Role")
                            .on_value_change({
                                let picked = picked.clone();
                                move |name: String| picked.set(role_index_of(&name))
                            }),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        grid_look(),
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .px_5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .sm(|look| look.grid()),
                    ]))
                    .child(div().child("Permission"))
                    .children(ROLES.into_iter().map(|role| {
                        div()
                            .id(role)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap_1()
                                    .py_2(),
                            )
                            .when(role == ROLES[OWNER], |parent| {
                                parent.child(LockIcon::new().look(Look::new().size_3()))
                            })
                            .child(role)
                    })),
            )
            .child(div().look(Look::new().flex().flex_col().pb_3()).children(
                (0..PERMISSIONS.len()).flat_map(|index| {
                    PermissionRow::new(grants())
                        .key(index)
                        .index(index)
                        .picked(picked())
                        .on_change(change)
                        .roots(window, cx)
                }),
            ))
            .child(
                Fold::new().open(has_changes).child(
                    div()
                        .look(panel_foot_look())
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_1p5().tabular())
                                .child(
                                    MinusIcon::new().look(
                                        Look::new()
                                            .text_color(theme().warning_foreground)
                                            .size_3p5(),
                                    ),
                                )
                                .child(count_of(change_count, "unsaved change", None)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_1p5())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(discard)
                                        .child("Discard"),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().rounded(theme().radius_md))
                                        .size(ButtonSize::Sm)
                                        .on_click(save)
                                        .child("Save permissions"),
                                ),
                        ),
                ),
            )
    }
}
