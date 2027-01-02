use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::calm_check::CalmCheck;
use super::data::{Fields, Source, StepId, URL_PREFIX, role_label_of, source_of, step_of};

fn kept_source_of(fields: &Fields, skipped: &[StepId]) -> Option<&'static Source> {
    if skipped.contains(&"source") {
        return None;
    }
    source_of(fields.source)
}

fn people_line_of(fields: &Fields) -> String {
    let count = fields.invites.len();
    let role = role_label_of(fields.role);
    if count == 1 {
        return format!("1 person invited as {role}");
    }
    format!("{count} people invited as {role}")
}

fn is_team_skipped_of(fields: &Fields, skipped: &[StepId]) -> bool {
    let is_skipped = skipped.contains(&"team");
    let has_nobody = fields.invites.is_empty();
    is_skipped || has_nobody
}

struct ReviewRow {
    key: Key,
    step: StepId,
    is_locked: bool,
    is_pressed: bool,
    on_edit: EventHandler<StepId>,
    children: Vec<AnyElement>,
}

component!(ReviewRow);

impl ReviewRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step: "",
            is_locked: false,
            is_pressed: false,
            on_edit: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn step(mut self, step: StepId) -> Self {
        self.step = step;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(StepId) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl ParentElement for ReviewRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ReviewRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            is_locked,
            is_pressed,
            on_edit,
            children,
            ..
        } = self;

        let label = step_of(step).label;
        let look = pressed_quiet_of(is_pressed);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_0p5()
                                    .text_size(px(13.0)),
                            )
                            .children(children),
                    )
                    .child(
                        Button::new()
                            .look(look)
                            .r#type("button")
                            .variant(ButtonVariant::Link)
                            .size(ButtonSize::Sm)
                            .aria_label(format!("Edit {label}"))
                            .disabled(is_locked)
                            .on_click(move |_| on_edit.call(step))
                            .child("Edit"),
                    ),
            )
    }
}

struct Skipped {
    key: Key,
}

component!(Skipped);

impl Skipped {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Skipped {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().text_color(theme().muted_foreground))
            .child("Skipped. You can do it later")
    }
}

pub struct ReviewStep {
    key: Key,
    fields: Fields,
    skipped: Vec<StepId>,
    is_locked: bool,
    pressed: Option<&'static str>,
    on_edit: EventHandler<StepId>,
}

component!(ReviewStep);

#[allow(dead_code)]
impl ReviewStep {
    #[track_caller]
    pub fn new(fields: Fields, skipped: Vec<StepId>) -> Self {
        Self {
            key: Key::here(),
            fields,
            skipped,
            is_locked: false,
            pressed: None,
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(StepId) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for ReviewStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            fields,
            skipped,
            is_locked,
            pressed,
            on_edit,
            ..
        } = self;

        let source = kept_source_of(&fields, &skipped);
        let is_team_skipped = is_team_skipped_of(&fields, &skipped);
        let is_workspace_pressed = pressed == Some("edit-workspace");
        let is_source_pressed = pressed == Some("edit-source");
        let is_team_pressed = pressed == Some("edit-team");
        let name = fields.name.trim();
        let connection = fields.connection.trim();
        let people_line = people_line_of(&fields);
        let addresses = fields.invites.join(", ");
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                ReviewRow::new()
                    .step("workspace")
                    .is_locked(is_locked)
                    .is_pressed(is_workspace_pressed)
                    .on_edit({
                        let on_edit = on_edit.clone();
                        move |event| on_edit.call(event)
                    })
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(name.to_string()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("{URL_PREFIX}{}", fields.slug)),
                    ),
            )
            .child(
                ReviewRow::new()
                    .step("source")
                    .is_locked(is_locked)
                    .is_pressed(is_source_pressed)
                    .on_edit({
                        let on_edit = on_edit.clone();
                        move |event| on_edit.call(event)
                    })
                    .map(|parent| {
                        if let Some(source) = source {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_2()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(BrandTile::new().brand(source.brand))
                                    .child(
                                        div()
                                            .look(Look::new().truncate())
                                            .child(format!("{}, as {connection}", source.name)),
                                    ),
                            );
                        }
                        parent.child(Skipped::new())
                    }),
            )
            .child(
                ReviewRow::new()
                    .step("team")
                    .is_locked(is_locked)
                    .is_pressed(is_team_pressed)
                    .on_edit(move |event| on_edit.call(event))
                    .map(|parent| {
                        if is_team_skipped {
                            return parent.child(Skipped::new());
                        }
                        parent
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(people_line),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(addresses),
                            )
                    }),
            )
    }
}

fn summary_of(fields: &Fields, skipped: &[StepId]) -> String {
    let slug = &fields.slug;
    let mut sentences = vec![format!("It lives at {URL_PREFIX}{slug}.")];
    if let Some(source) = kept_source_of(fields, skipped) {
        let name = source.name;
        sentences.push(format!("{name} is connected."));
    }
    let has_invites = !fields.invites.is_empty();
    let is_team_kept = !skipped.contains(&"team");
    let has_team = has_invites && is_team_kept;
    if has_team {
        let people_line = people_line_of(fields);
        sentences.push(format!("{people_line}."));
    }
    sentences.join(" ")
}

pub struct Success {
    key: Key,
    fields: Fields,
    skipped: Vec<StepId>,
    on_restart: EventHandler<()>,
}

component!(Success);

#[allow(dead_code)]
impl Success {
    #[track_caller]
    pub fn new(fields: Fields, skipped: Vec<StepId>) -> Self {
        Self {
            key: Key::here(),
            fields,
            skipped,
            on_restart: Callback::new(|_| {}),
        }
    }

    pub fn on_restart(mut self, on_restart: impl Fn(()) + 'static) -> Self {
        self.on_restart = Callback::new(on_restart);
        self
    }
}

impl RenderOnce for Success {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            fields,
            skipped,
            on_restart,
            ..
        } = self;

        let name = fields.name.trim();
        let summary = summary_of(&fields, &skipped);
        html::tag()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_4()
                    .py_1()
                    .transition(Moves::OPACITY, 300, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .data("success", true)
            .tabindex(-1)
            .child(CalmCheck::new())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(format!("{name} is ready")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .line_height(relative(1.625)),
                            )
                            .child(summary),
                    ),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_restart.call(()))
                    .child("Set up another workspace"),
            )
    }
}
