use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CodeIcon;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::streamed_text::use_revealed_count;

use super::data::{CodeLine, DiffKind, DiffLine, FILE_NAME, changes, lines_of, source_of};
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

fn line_number_of(lines: &[CodeLine], key: &str) -> usize {
    let index = lines.iter().position(|line| line.key == key);
    index.unwrap_or_default() + 1
}

/// A line that the revision added lights for a moment when it lands; the
/// lines around it do not move.
fn landing_class_of(is_revised: bool) -> &'static str {
    if is_revised {
        return "bg-primary/0 transition-colors duration-1000 ease-out starting:bg-primary/25";
    }
    "transition-opacity duration-300 starting:opacity-0"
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
fn CodeRows(
    #[prop(into)] lines: Signal<Vec<CodeLine>>,
    #[prop(into)] marks_revision: Signal<bool>,
) -> impl IntoView {
    view! {
        <ol class=ROWS>
            <For
                each=move || lines.get()
                key=|line| line.key
                children=move |line| {
                    let key = line.key;
                    let number = move || lines.with(|lines| line_number_of(lines, key));
                    let classes = move || {
                        let is_new = !is_first_version_key(key);
                        let is_revised = marks_revision.get() && is_new;
                        cn(&[ROW, landing_class_of(is_revised)])
                    };
                    view! {
                        <li class=classes>
                            <span class="text-muted-foreground/60 w-5 shrink-0 text-end tabular-nums select-none">
                                {number}
                            </span>
                            <code class="whitespace-pre">{line.text}</code>
                        </li>
                    }
                }
            />
        </ol>
    }
}

/// Only this list re-renders while the first version is written.
#[component]
fn StreamedCode(#[prop(into)] is_active: Signal<bool>) -> impl IntoView {
    let total = lines_of(1).len();
    let count = use_revealed_count(Signal::stored(total), is_active, Signal::stored(LINE_MS), 1);
    let lines = Signal::derive(move || {
        let mut lines = lines_of(1);
        lines.truncate(count.get());
        lines
    });

    view! { <CodeRows lines=lines marks_revision=false /> }
}

fn change_row(line: DiffLine) -> impl IntoView {
    let classes = cn(&[ROW, diff_class_of(line.kind)]);

    view! {
        <li class=classes>
            <span aria-hidden="true" class="text-muted-foreground w-5 shrink-0 text-center select-none">
                {diff_sign_of(line.kind)}
            </span>
            <span class="sr-only">{diff_word_of(line.kind)}</span>
            <code class="whitespace-pre">{line.line.text}</code>
        </li>
    }
}

/// What the revision changed, line by line.
#[component]
fn ChangeRows() -> impl IntoView {
    let rows = changes().into_iter().map(change_row);

    view! { <ol class=ROWS>{rows.collect_view()}</ol> }
}

/// The artifact: the file's code as it is written, its versions, what the
/// revision changed and the button that applies a version.
#[component]
pub fn ArtifactPanel(
    #[prop(into)] state: Signal<ArtifactState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] is_active: Signal<bool>,
    on_action: Callback<ArtifactAction>,
    on_apply: Callback<()>,
    class: &'static str,
) -> impl IntoView {
    let stage = Memo::new(move |_| state.with(|state| state.stage));
    let version = Memo::new(move |_| state.with(|state| state.version));
    let view = Memo::new(move |_| state.with(|state| state.view));
    let is_empty = move || stage.get() == Stage::Idle;
    let is_writing = move || stage.get() == Stage::Writing;
    let is_ready = Memo::new(move |_| stage.get() >= Stage::Written);
    let has_revision = Memo::new(move |_| stage.get() == Stage::Revised);
    let shows_changes = Memo::new(move |_| {
        let is_changes_view = view.get() == ArtifactView::Changes;
        has_revision.get() && is_changes_view
    });
    let shows_code = move || is_ready.get() && !shows_changes.get();
    let lines = Signal::derive(move || lines_of(version.get()));
    let source = Signal::derive(move || lines.with(|lines| source_of(lines)));
    let status = Signal::derive(move || status_of(stage.get(), version.get()));
    let apply_state = Signal::derive(move || {
        state.with(|state| {
            let is_applied_version = state.applied_version == Some(state.version);
            apply_state_of(state.apply, is_applied_version)
        })
    });
    let apply_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("apply");
        pressed_solid_of(is_pressed).to_string()
    });
    let version_value = Signal::derive(move || format!("v{}", version.get()));
    let view_value = Signal::derive(move || view.get().value().to_string());
    let change_version = Callback::new(move |value: String| {
        let version = version_of(&value);
        on_action.run(ArtifactAction::Version(version));
    });
    let change_view = Callback::new(move |value: String| {
        let view = view_of(&value);
        on_action.run(ArtifactAction::View(view));
    });
    let added = format!("+{}", count_of(DiffKind::Added));
    let removed = format!("-{}", count_of(DiffKind::Removed));
    let classes = cn(&["flex min-h-0 flex-col gap-3", class]);

    view! {
        <div class=classes>
            <header class="flex items-center gap-2.5">
                <span aria-hidden="true" class=KEYCAP>
                    <CodeIcon class="size-3.5" />
                </span>
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h3 class="truncate font-mono text-[13px] font-medium">{FILE_NAME}</h3>
                    <Show when=move || !is_empty()>
                        <Swap swap_key=status class="text-muted-foreground text-xs">
                            {status.get_untracked()}
                        </Swap>
                    </Show>
                </div>
                <Show when=move || is_ready.get()>
                    <CopyButton text=source label="Copy the code" />
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        state=apply_state
                        labels=MorphLabels::new("Apply", "Applying", "Applied")
                        on_click=move |_: leptos::ev::MouseEvent| on_apply.run(())
                        class=apply_class
                    />
                </Show>
            </header>
            <Show when=move || has_revision.get()>
                <div class="flex flex-wrap items-center gap-2">
                    <Segments
                        label="Version"
                        value=version_value
                        segments=version_segments()
                        on_value_change=change_version
                    />
                    <Segments
                        label="View"
                        value=view_value
                        segments=view_segments()
                        on_value_change=change_view
                    />
                    <span class="text-muted-foreground ms-auto text-xs tabular-nums">
                        <span class="text-success-foreground">{added.clone()}</span>
                        " "
                        <span class="text-destructive-ink">{removed.clone()}</span>
                    </span>
                </div>
            </Show>
            <div class="bg-foreground/[0.04] min-h-0 flex-1 overflow-auto rounded-lg">
                <Show when=is_empty>
                    <p class="text-muted-foreground p-4 text-[13px]">
                        "Nothing made yet. Ask for a section and its code is written here."
                    </p>
                </Show>
                <Show when=is_writing>
                    <StreamedCode is_active=is_active />
                </Show>
                <Show when=shows_code>
                    <CodeRows lines=lines marks_revision=has_revision />
                </Show>
                <Show when=move || shows_changes.get()>
                    <ChangeRows />
                </Show>
            </div>
        </div>
    }
    .into_any()
}
