use dioxus::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::calm_check::CalmCheck;
use super::data::{Fields, Source, StepId, URL_PREFIX, role_label_of, source_of, step_of};

/// The source the workspace starts with: none when the step was skipped.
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

/// One thing the wizard will create, with the way back to the step that
/// sets it.
#[component]
fn ReviewRow(
    step: StepId,
    is_locked: bool,
    is_pressed: bool,
    on_edit: EventHandler<StepId>,
    children: Element,
) -> Element {
    let label = step_of(step).label;
    let class = pressed_quiet_of(is_pressed);
    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-col gap-1 rounded-lg p-3",
            dt { class: "text-muted-foreground text-xs", "{label}" }
            dd { class: "flex items-start gap-3",
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5 text-[13px]", {children} }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Link,
                    size: ButtonSize::Sm,
                    "aria-label": "Edit {label}",
                    disabled: is_locked,
                    onclick: move |_| on_edit.call(step),
                    class,
                    "Edit"
                }
            }
        }
    }
}

/// What a row says when its step was skipped.
#[component]
fn Skipped() -> Element {
    rsx! {
        p { class: "text-muted-foreground", "Skipped. You can do it later" }
    }
}

/// What the wizard will create, one row per step, each with its Edit link.
#[component]
pub fn ReviewStep(
    fields: Fields,
    skipped: Vec<StepId>,
    /// While the workspace is being created nothing can be changed any more.
    is_locked: bool,
    pressed: Option<&'static str>,
    on_edit: EventHandler<StepId>,
) -> Element {
    let source = kept_source_of(&fields, &skipped);
    let is_team_skipped = is_team_skipped_of(&fields, &skipped);
    let is_workspace_pressed = pressed == Some("edit-workspace");
    let is_source_pressed = pressed == Some("edit-source");
    let is_team_pressed = pressed == Some("edit-team");
    let name = fields.name.trim();
    let connection = fields.connection.trim();
    let people_line = people_line_of(&fields);
    let addresses = fields.invites.join(", ");
    rsx! {
        dl { class: "flex flex-col gap-2",
            ReviewRow {
                step: "workspace",
                is_locked,
                is_pressed: is_workspace_pressed,
                on_edit,
                p { class: "truncate font-medium", "{name}" }
                p { class: "text-muted-foreground truncate text-xs", "{URL_PREFIX}{fields.slug}" }
            }
            ReviewRow {
                step: "source",
                is_locked,
                is_pressed: is_source_pressed,
                on_edit,
                if let Some(source) = source {
                    p { class: "flex min-w-0 items-center gap-2 font-medium",
                        BrandTile { brand: source.brand }
                        span { class: "truncate", "{source.name}, as {connection}" }
                    }
                } else {
                    Skipped {}
                }
            }
            ReviewRow {
                step: "team",
                is_locked,
                is_pressed: is_team_pressed,
                on_edit,
                if is_team_skipped {
                    Skipped {}
                } else {
                    p { class: "font-medium", "{people_line}" }
                    p { class: "text-muted-foreground text-xs break-words", "{addresses}" }
                }
            }
        }
    }
}

/// What the workspace starts with, in one or two short sentences.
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

/// The workspace that now exists, with what it starts with.
#[component]
pub fn Success(fields: Fields, skipped: Vec<StepId>, on_restart: EventHandler<()>) -> Element {
    let name = fields.name.trim();
    let summary = summary_of(&fields, &skipped);
    rsx! {
        div {
            "data-success": "true",
            tabindex: "-1",
            class: "flex flex-col items-start gap-4 py-1 transition-opacity duration-300 outline-none starting:opacity-0",
            CalmCheck {}
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold text-balance", "{name} is ready" }
                p { class: "text-muted-foreground text-[13px] leading-relaxed text-pretty",
                    "{summary}"
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                onclick: move |_| on_restart.call(()),
                "Set up another workspace"
            }
        }
    }
}
