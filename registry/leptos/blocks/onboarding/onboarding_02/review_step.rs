use leptos::prelude::*;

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
    is_locked: Signal<bool>,
    is_pressed: Signal<bool>,
    on_edit: Callback<StepId>,
    children: Children,
) -> impl IntoView {
    let label = step_of(step).label;
    let edit_label = format!("Edit {label}");
    let class = Signal::derive(move || {
        let look = pressed_quiet_of(is_pressed.get());
        look.to_string()
    });
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-1 rounded-lg p-3">
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class="flex items-start gap-3">
                <div class="flex min-w-0 flex-1 flex-col gap-0.5 text-[13px]">{children()}</div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Link
                    size=ButtonSize::Sm
                    attr:aria-label=edit_label
                    disabled=is_locked
                    on_click=move |_| on_edit.run(step)
                    class=class
                >
                    "Edit"
                </Button>
            </dd>
        </div>
    }
}

/// What a row says when its step was skipped.
#[component]
fn Skipped() -> impl IntoView {
    view! { <p class="text-muted-foreground">"Skipped. You can do it later"</p> }
}

/// What the wizard will create, one row per step, each with its Edit link.
#[component]
pub fn ReviewStep(
    fields: Memo<Fields>,
    skipped: Memo<Vec<StepId>>,
    /// While the workspace is being created nothing can be changed any more.
    is_locked: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_edit: Callback<StepId>,
) -> impl IntoView {
    let source = Signal::derive(move || {
        let skipped = skipped.get();
        fields.with(|fields| kept_source_of(fields, &skipped))
    });
    let is_team_skipped = Signal::derive(move || {
        let skipped = skipped.get();
        fields.with(|fields| is_team_skipped_of(fields, &skipped))
    });
    let is_workspace_pressed = Signal::derive(move || pressed.get() == Some("edit-workspace"));
    let is_source_pressed = Signal::derive(move || pressed.get() == Some("edit-source"));
    let is_team_pressed = Signal::derive(move || pressed.get() == Some("edit-team"));
    let name = move || fields.with(|fields| fields.name.trim().to_string());
    let slug = move || fields.with(|fields| fields.slug.clone());
    let source_line = move || {
        let Some(source) = source.get() else {
            return view! { <Skipped /> }.into_any();
        };
        let connection = fields.with(|fields| fields.connection.trim().to_string());
        view! {
            <p class="flex min-w-0 items-center gap-2 font-medium">
                <BrandTile brand=source.brand />
                <span class="truncate">{source.name}", as "{connection}</span>
            </p>
        }
        .into_any()
    };
    let team_lines = move || {
        if is_team_skipped.get() {
            return view! { <Skipped /> }.into_any();
        }
        let people_line = fields.with(people_line_of);
        let addresses = fields.with(|fields| fields.invites.join(", "));
        view! {
            <p class="font-medium">{people_line}</p>
            <p class="text-muted-foreground text-xs break-words">{addresses}</p>
        }
        .into_any()
    };

    view! {
        <dl class="flex flex-col gap-2">
            <ReviewRow
                step="workspace"
                is_locked=is_locked
                is_pressed=is_workspace_pressed
                on_edit=on_edit
            >
                <p class="truncate font-medium">{name}</p>
                <p class="text-muted-foreground truncate text-xs">{URL_PREFIX}{slug}</p>
            </ReviewRow>
            <ReviewRow
                step="source"
                is_locked=is_locked
                is_pressed=is_source_pressed
                on_edit=on_edit
            >
                {source_line}
            </ReviewRow>
            <ReviewRow step="team" is_locked=is_locked is_pressed=is_team_pressed on_edit=on_edit>
                {team_lines}
            </ReviewRow>
        </dl>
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
pub fn Success(
    fields: Memo<Fields>,
    skipped: Memo<Vec<StepId>>,
    on_restart: Callback<()>,
) -> impl IntoView {
    let name = move || fields.with(|fields| fields.name.trim().to_string());
    let summary = move || {
        let skipped = skipped.get();
        fields.with(|fields| summary_of(fields, &skipped))
    };
    view! {
        <div
            data-success="true"
            tabindex="-1"
            class="flex flex-col items-start gap-4 py-1 transition-opacity duration-300 outline-none starting:opacity-0"
        >
            <CalmCheck />
            <div class="flex flex-col gap-1">
                <h2 class="text-lg font-semibold text-balance">{name}" is ready"</h2>
                <p class="text-muted-foreground text-[13px] leading-relaxed text-pretty">
                    {summary}
                </p>
            </div>
            <Button r#type="button" variant=ButtonVariant::Outline on_click=move |_| on_restart.run(())>
                "Set up another workspace"
            </Button>
        </div>
    }
}
