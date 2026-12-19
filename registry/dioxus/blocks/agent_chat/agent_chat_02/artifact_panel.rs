use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CodeIcon;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::streamed_text::use_revealed_count;

use super::data::{CodeLine, DiffKind, FILE_NAME, changes, lines_of, source_of};
use super::session::{ArtifactAction, ArtifactState, ArtifactView, Stage};

const LINE_MS: u32 = 150;

const KEYCAP: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const ROWS: &str = "min-w-max py-2 font-mono text-xs leading-5";

const ROW: &str = "flex gap-3 px-3";

fn version_segments() -> Vec<Segment> {
    vec![Segment::new("v1", "v1"), Segment::new("v2", "v2")]
}

fn view_segments() -> Vec<Segment> {
    vec![
        Segment::new(ArtifactView::Code.value(), "Code"),
        Segment::new(ArtifactView::Changes.value(), "Changes"),
    ]
}

fn is_first_version_key(key: &str) -> bool {
    let first = lines_of(1);
    first.iter().any(|line| line.key == key)
}

fn count_of(kind: DiffKind) -> usize {
    let changes = changes();
    changes.iter().filter(|line| line.kind == kind).count()
}

fn status_of(stage: Stage, version: u8) -> String {
    if stage == Stage::Writing {
        return "Writing".to_string();
    }
    if stage == Stage::Revising {
        return "Revising".to_string();
    }
    format!("Version {version}")
}

fn apply_state_of(apply: MorphState, is_applied_version: bool) -> MorphState {
    if apply == MorphState::Busy {
        return MorphState::Busy;
    }
    if is_applied_version {
        return MorphState::Done;
    }
    MorphState::Idle
}

fn version_of(value: &str) -> u8 {
    if value == "v2" {
        return 2;
    }
    1
}

fn view_of(value: &str) -> ArtifactView {
    if value == ArtifactView::Changes.value() {
        return ArtifactView::Changes;
    }
    ArtifactView::Code
}

/// A line that the revision added lights for a moment when it lands; the
/// lines around it do not move.
fn landing_class_of(is_revised: bool) -> &'static str {
    if is_revised {
        return "bg-primary/0 transition-colors duration-1000 ease-out starting:bg-primary/25";
    }
    "transition-opacity duration-300 starting:opacity-0"
}

fn row_class_of(key: &str, marks_revision: bool) -> String {
    let is_new = !is_first_version_key(key);
    let is_revised = marks_revision && is_new;
    cn(&[ROW, landing_class_of(is_revised)])
}

fn diff_sign_of(kind: DiffKind) -> &'static str {
    match kind {
        DiffKind::Same => " ",
        DiffKind::Added => "+",
        DiffKind::Removed => "-",
    }
}

fn diff_class_of(kind: DiffKind) -> &'static str {
    match kind {
        DiffKind::Same => "",
        DiffKind::Added => "bg-success/10",
        DiffKind::Removed => "bg-destructive/10 text-muted-foreground line-through",
    }
}

fn diff_word_of(kind: DiffKind) -> &'static str {
    match kind {
        DiffKind::Same => "",
        DiffKind::Added => "Added: ",
        DiffKind::Removed => "Removed: ",
    }
}

/// The lines of a version, keyed so a line the revision kept stays in
/// place.
#[component]
fn CodeRows(lines: Vec<CodeLine>, marks_revision: bool) -> Element {
    rsx! {
        ol { class: ROWS,
            for (index, line) in lines.into_iter().enumerate() {
                li {
                    key: "{line.key}",
                    class: row_class_of(line.key, marks_revision),
                    span { class: "text-muted-foreground/60 w-5 shrink-0 text-end tabular-nums select-none",
                        "{index + 1}"
                    }
                    code { class: "whitespace-pre", "{line.text}" }
                }
            }
        }
    }
}

/// Only this list re-renders while the first version is written.
#[component]
fn StreamedCode(is_active: bool) -> Element {
    let mut lines = lines_of(1);
    let count = use_revealed_count(lines.len(), is_active, LINE_MS, 1);
    lines.truncate(count);

    rsx! {
        CodeRows { lines, marks_revision: false }
    }
}

/// What the revision changed, line by line.
#[component]
fn ChangeRows() -> Element {
    rsx! {
        ol { class: ROWS,
            for line in changes() {
                li {
                    key: "{line.line.key}",
                    class: cn(&[ROW, diff_class_of(line.kind)]),
                    span {
                        aria_hidden: "true",
                        class: "text-muted-foreground w-5 shrink-0 text-center select-none",
                        "{diff_sign_of(line.kind)}"
                    }
                    span { class: "sr-only", "{diff_word_of(line.kind)}" }
                    code { class: "whitespace-pre", "{line.line.text}" }
                }
            }
        }
    }
}

/// The artifact: the file's code as it is written, its versions, what the
/// revision changed and the button that applies a version.
#[component]
pub fn ArtifactPanel(
    state: ArtifactState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_action: EventHandler<ArtifactAction>,
    on_apply: EventHandler<()>,
    class: &'static str,
) -> Element {
    let stage = state.stage;
    let version = state.version;
    let is_empty = stage == Stage::Idle;
    let is_writing = stage == Stage::Writing;
    let is_ready = stage >= Stage::Written;
    let has_revision = stage == Stage::Revised;
    let is_changes_view = state.view == ArtifactView::Changes;
    let shows_changes = has_revision && is_changes_view;
    let shows_code = is_ready && !shows_changes;
    let lines = lines_of(version);
    let source = source_of(&lines);
    let status = status_of(stage, version);
    let is_applied_version = state.applied_version == Some(version);
    let apply_state = apply_state_of(state.apply, is_applied_version);
    let is_apply_pressed = pressed == Some("apply");
    let apply_class = pressed_solid_of(is_apply_pressed);
    let version_value = format!("v{version}");
    let view_value = state.view.value();
    let added = count_of(DiffKind::Added);
    let removed = count_of(DiffKind::Removed);
    let classes = cn(&["flex min-h-0 flex-col gap-3", class]);
    let change_version = move |value: String| {
        let version = version_of(&value);
        on_action.call(ArtifactAction::Version(version));
    };
    let change_view = move |value: String| {
        let view = view_of(&value);
        on_action.call(ArtifactAction::View(view));
    };

    rsx! {
        div { class: classes,
            header { class: "flex items-center gap-2.5",
                span { aria_hidden: "true", class: KEYCAP,
                    CodeIcon { class: "size-3.5" }
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h3 { class: "truncate font-mono text-[13px] font-medium", "{FILE_NAME}" }
                    if !is_empty {
                        Swap {
                            swap_key: status.clone(),
                            class: "text-muted-foreground text-xs",
                            "{status}"
                        }
                    }
                }
                if is_ready {
                    CopyButton { text: source, label: "Copy the code" }
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        state: apply_state,
                        labels: MorphLabels::new("Apply", "Applying", "Applied"),
                        onclick: move |_| on_apply.call(()),
                        class: apply_class,
                    }
                }
            }
            if has_revision {
                div { class: "flex flex-wrap items-center gap-2",
                    Segments {
                        label: "Version",
                        value: version_value,
                        segments: version_segments(),
                        on_value_change: change_version,
                    }
                    Segments {
                        label: "View",
                        value: view_value,
                        segments: view_segments(),
                        on_value_change: change_view,
                    }
                    span { class: "text-muted-foreground ms-auto text-xs tabular-nums",
                        span { class: "text-success-foreground", "+{added}" }
                        " "
                        span { class: "text-destructive-ink", "-{removed}" }
                    }
                }
            }
            div { class: "bg-foreground/[0.04] min-h-0 flex-1 overflow-auto rounded-lg",
                if is_empty {
                    p { class: "text-muted-foreground p-4 text-[13px]",
                        "Nothing made yet. Ask for a section and its code is written here."
                    }
                }
                if is_writing {
                    StreamedCode { is_active }
                }
                if shows_code {
                    CodeRows { lines, marks_revision: has_revision }
                }
                if shows_changes {
                    ChangeRows {}
                }
            }
        }
    }
}
