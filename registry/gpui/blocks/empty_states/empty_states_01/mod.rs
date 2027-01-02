pub mod motion_parts;
pub mod project_rows;

use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{FolderPlusIcon, PlusIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;

use self::motion_parts::fade_presence;
use self::project_rows::{DraftProjectRow, Project, ProjectRow};

const WORKSPACE_NAME: &str = "Mossline";

const EMPTY_SLOT: &str = "empty";

const LIST_SLOT: &str = "list";

const DRAFT_KEY: &str = "draft";

fn list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

#[derive(Clone, PartialEq)]
enum ListRow {
    Draft,
    Project(Project),
}

fn project_count_of(count: usize) -> String {
    if count == 0 {
        return "No projects".to_string();
    }
    if count == 1 {
        return "1 project".to_string();
    }
    format!("{count} projects")
}

fn slot_of(shows_list: bool) -> &'static str {
    if shows_list {
        return LIST_SLOT;
    }
    EMPTY_SLOT
}

fn row_key_of(row: &ListRow) -> String {
    match row {
        ListRow::Draft => DRAFT_KEY.to_string(),
        ListRow::Project(project) => project.id.clone(),
    }
}

fn list_rows_of(is_creating: bool, projects: &[Project]) -> Vec<ListRow> {
    let mut rows = Vec::new();
    if is_creating {
        rows.push(ListRow::Draft);
    }
    let project_rows = projects.iter().cloned().map(ListRow::Project);
    rows.extend(project_rows);
    rows
}

fn kept_rows_of(current: Vec<ListRow>, previous: &[ListRow]) -> Vec<ListRow> {
    if !current.is_empty() {
        return current;
    }
    previous.to_vec()
}

struct EmptyProjects {
    key: Key,
    on_create: EventHandler<()>,
}

component!(EmptyProjects);

impl EmptyProjects {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_create: Callback::new(|_| {}),
        }
    }

    pub fn on_create(mut self, on_create: impl Fn(()) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }
}

impl RenderOnce for EmptyProjects {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_create, .. } = self;

        div()
            .look(
                Look::new()
                    .hairline_border()
                    .border_color(theme().foreground.opacity(0.2))
                    .flex()
                    .flex_col()
                    .items_center()
                    .rounded(theme().radius_xl)
                    .border_dashed()
                    .px_6()
                    .py_12()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(FolderPlusIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_4()
                            .max_w_96()
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child(
                        format!(
                            "{WORKSPACE_NAME} has no projects yet, create one to group the tasks behind a goal"
                        ),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_4())
                    .on_click(move |_| on_create.call(()))
                    .child(PlusIcon::new())
                    .child("Create project"),
            )
    }
}

struct ProjectList {
    key: Key,
    projects: Signal<Vec<Project>>,
    is_creating: Signal<bool>,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
    on_delete: EventHandler<String>,
}

roots!(ProjectList);

impl ProjectList {
    #[track_caller]
    pub fn new(projects: Signal<Vec<Project>>, is_creating: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            projects,
            is_creating,
            on_create: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
            on_delete: Callback::new(|_| {}),
        }
    }

    pub fn on_create(mut self, on_create: impl Fn(String) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_delete(mut self, on_delete: impl Fn(String) + 'static) -> Self {
        self.on_delete = Callback::new(on_delete);
        self
    }
}

impl RenderRoots for ProjectList {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            projects,
            is_creating,
            on_create,
            on_cancel,
            on_delete,
            ..
        } = self;

        let kept_rows = use_hook(window, cx, || CopyValue::new(Vec::<ListRow>::new()));
        let current = list_rows_of(is_creating(), &projects.read());
        let shown_rows = kept_rows_of(current, &kept_rows.peek());
        *kept_rows.write() = shown_rows.clone();
        let rows = use_presence_list(window, cx, &shown_rows, row_key_of, PresenceMode::Sync);
        let list_rows = rows.rows();
        Roots::new().children(list_rows.into_iter().map(|row| {
            match row.item {
                ListRow::Draft => DraftProjectRow::new(row.presence)
                    .key(row.key.clone())
                    .on_create({
                        let on_create = on_create.clone();
                        move |event| on_create.call(event)
                    })
                    .on_cancel({
                        let on_cancel = on_cancel.clone();
                        move |event| on_cancel.call(event)
                    })
                    .into_any_element(),
                ListRow::Project(project) => ProjectRow::new(project, row.presence)
                    .key(row.key.clone())
                    .on_delete({
                        let on_delete = on_delete.clone();
                        move |event| on_delete.call(event)
                    })
                    .into_any_element(),
            }
        }))
    }
}

struct SwapSlot {
    key: Key,
    slot: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    projects: Signal<Vec<Project>>,
    is_creating: Signal<bool>,
    on_start: EventHandler<()>,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
    on_delete: EventHandler<String>,
}

component!(SwapSlot);

impl SwapSlot {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        projects: Signal<Vec<Project>>,
        is_creating: Signal<bool>,
    ) -> Self {
        Self {
            key: Key::here(),
            slot: "",
            presence,
            motion,
            projects,
            is_creating,
            on_start: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
            on_delete: Callback::new(|_| {}),
        }
    }

    pub fn slot(mut self, slot: &'static str) -> Self {
        self.slot = slot;
        self
    }

    pub fn on_start(mut self, on_start: impl Fn(()) + 'static) -> Self {
        self.on_start = Callback::new(on_start);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(String) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_delete(mut self, on_delete: impl Fn(String) + 'static) -> Self {
        self.on_delete = Callback::new(on_delete);
        self
    }
}

impl RenderOnce for SwapSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            slot,
            presence,
            motion,
            projects,
            is_creating,
            on_start,
            on_create,
            on_cancel,
            on_delete,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        if slot == EMPTY_SLOT {
            return div()
                .look(presence.look())
                .child(EmptyProjects::new().on_create(move |event| on_start.call(event)))
                .carried(presence)
                .into_any_element();
        }
        div()
            .look(cn([list_look(), presence.look()]))
            .role(Role::List)
            .aria_label("Projects")
            .children(
                ProjectList::new(projects, is_creating)
                    .on_create(move |event| on_create.call(event))
                    .on_cancel(move |event| on_cancel.call(event))
                    .on_delete(move |event| on_delete.call(event))
                    .roots(window, cx),
            )
            .carried(presence)
            .into_any_element()
    }
}

pub struct EmptyStates01 {
    key: Key,
}

component!(EmptyStates01);
ndekoui_gpui::default_new!(EmptyStates01);

#[allow(dead_code)]
impl EmptyStates01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptyStates01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let projects = use_signal(window, cx, Vec::<Project>::new);
        let is_creating = use_signal(window, cx, || false);
        let next_id = use_signal(window, cx, || 1_u32);
        let has_projects = !projects.read().is_empty();
        let shows_list = has_projects || is_creating();
        let slot = slot_of(shows_list);
        let count = project_count_of(projects.read().len());
        let swap = use_swap(window, cx, &slot, |slot: &&'static str| *slot);
        let swap_rows = swap.rows();
        let swap_motion = fade_presence();
        let start_creating = {
            let is_creating = is_creating.clone();
            move |()| is_creating.set(true)
        };
        let cancel_creating = {
            let is_creating = is_creating.clone();
            move |()| is_creating.set(false)
        };
        let create = {
            let is_creating = is_creating.clone();
            let projects = projects.clone();
            move |name: String| {
                let number = *next_id.peek();
                let id = format!("project-{number}");
                let project = Project { id, name };
                projects.with_mut(|current| current.insert(0, project));
                *next_id.write() += 1;
                is_creating.set(false);
            }
        };
        let remove = {
            let projects = projects.clone();
            move |project_id: String| {
                projects.with_mut(|current| current.retain(|project| project.id != project_id));
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .px_4()
                    .py_8()
                    .sm(|look| look.px_8().py_10()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(42.0)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_8()
                                    .items_center()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Projects"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(count),
                                    ),
                            )
                            .when(has_projects, |parent| {
                                parent.child(
                                    Button::new()
                                        .on_click({
                                            let is_creating = is_creating.clone();
                                            move |_| is_creating.set(true)
                                        })
                                        .disabled(is_creating())
                                        .child(PlusIcon::new())
                                        .child("New project"),
                                )
                            }),
                    )
                    .child(
                        AnimatedSize::new().look(Look::new().mt_5()).child(
                            div()
                                .look(Look::new().relative())
                                .children(swap_rows.into_iter().map(|row| {
                                    SwapSlot::new(row.presence, swap_motion, projects, is_creating)
                                        .key(row.key)
                                        .slot(row.item)
                                        .on_start(start_creating)
                                        .on_create(create)
                                        .on_cancel(cancel_creating)
                                        .on_delete(remove)
                                })),
                        ),
                    ),
            )
    }
}
