use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, CircleXIcon, GitBranchIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_id;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;

use super::data::{
    DECLINED_LINE, FILES, HUNKS, Hunk, OPENED_LINE, PULL_REQUEST_TITLE, REPOSITORY, RepoFile,
};
use super::diff_view::{ChangeCounts, ModifiedTile};
use super::session::{Decision, Stage};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const RESULT_LINE: &str = "min-w-0 transition-opacity duration-300 starting:opacity-0";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

fn hunks_of_file(file: &RepoFile) -> Vec<Hunk> {
    let all = HUNKS.iter().copied();
    let own = all.filter(|hunk| hunk.file_id == file.id);
    own.collect()
}

fn is_changed(file: &RepoFile) -> bool {
    HUNKS.iter().any(|hunk| hunk.file_id == file.id)
}

fn changed_files() -> Vec<&'static RepoFile> {
    let changed = FILES.iter().filter(|file| is_changed(file));
    changed.collect()
}

fn changed_file_view(file: &'static RepoFile) -> impl IntoView + use<> {
    let hunks = hunks_of_file(file);

    view! {
        <li class="flex items-center gap-2">
            <ModifiedTile />
            <span class="min-w-0 flex-1 truncate font-mono text-xs">{file.path}</span>
            <ChangeCounts hunks=hunks />
        </li>
    }
}

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn stage_key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "idle",
        Stage::Working => "working",
        Stage::Answering => "answering",
        Stage::Asking => "asking",
        Stage::Opening => "opening",
        Stage::Opened => "opened",
        Stage::Declined => "declined",
    }
}

/// The pull request the agent asks to open, with Allow and Deny. Enter on
/// the card allows, Escape anywhere in it denies.
#[component]
fn RequestBody(
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let title_id = use_id();
    let keys_id = use_id();
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            event.prevent_default();
            on_decide.run(Decision::Denied);
            return;
        }
        let is_on_card = event.target() == event.current_target();
        let is_enter = key == "Enter";
        if is_enter && is_on_card {
            event.prevent_default();
            on_decide.run(Decision::Approved);
        }
    };
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("allow");
        pressed_solid_of(is_pressed).to_string()
    });
    let allow = move |_: ev::MouseEvent| on_decide.run(Decision::Approved);
    let deny = move |_: ev::MouseEvent| on_decide.run(Decision::Denied);
    let labelled_by = title_id.clone();
    let described_by = keys_id.clone();
    let changed = changed_files();
    let changed_count = count_of(changed.len(), "file", None);
    let changed_rows = move || {
        let files = changed_files();
        let rows = files.into_iter().map(changed_file_view);
        rows.collect_view()
    };

    view! {
        <div
            role="group"
            tabindex="0"
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=decide_from_keys
            class=BODY
        >
            <div class="flex items-center gap-2.5">
                <BrandTile brand=BrandSlug::GitHub size=BrandTileSize::Lg title="GitHub" />
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h2 id=title_id class="text-sm font-medium">
                        "Open a pull request"
                    </h2>
                    <span class="text-muted-foreground truncate text-xs">{PULL_REQUEST_TITLE}</span>
                </div>
                <Badge variant=BadgeVariant::Warning class="hidden @md:inline-flex">
                    "Waiting on you"
                </Badge>
            </div>
            <p class="flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-1 font-mono text-xs">
                <GitBranchIcon class="text-muted-foreground size-3.5 shrink-0" />
                <span class="min-w-0 truncate">{REPOSITORY.branch}</span>
                <ArrowRightIcon class="text-muted-foreground size-3 shrink-0" />
                <span class="sr-only">"into"</span>
                <span>{REPOSITORY.base}</span>
            </p>
            <div class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2.5">
                <span class="text-muted-foreground text-xs">{changed_count} " changed"</span>
                <ul aria-label="Files changed" class="flex flex-col gap-1.5">
                    {changed_rows}
                </ul>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <Button r#type="button" size=ButtonSize::Sm on_click=allow class=allow_class>
                    "Allow"
                    <Kbd class="ms-0.5">"Enter"</Kbd>
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=deny
                >
                    "Deny"
                    <Kbd class="ms-0.5">"Esc"</Kbd>
                </Button>
                <span id=keys_id class="sr-only">
                    "Enter allows, Escape denies"
                </span>
            </div>
        </div>
    }
}

fn result_glyph_of(stage: Stage) -> AnyView {
    if stage == Stage::Opening {
        return view! { <Spinner attr:aria-hidden="true" /> }.into_any();
    }
    if stage == Stage::Declined {
        return view! { <CircleXIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any();
    }
    view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
        .into_any()
}

fn result_line_of(stage: Stage) -> &'static str {
    if stage == Stage::Opening {
        return "Opening the pull request";
    }
    if stage == Stage::Declined {
        return DECLINED_LINE;
    }
    OPENED_LINE
}

/// What became of the request. Keyed by stage in React: the line comes
/// back and fades in.
#[component]
fn ResultLine(#[prop(into)] stage: Signal<Stage>) -> impl IntoView {
    let swap_key = Signal::derive(move || {
        let key = stage_key_of(stage.get());
        key.to_string()
    });

    view! {
        <div class="flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5">
            <Swap swap_key=swap_key class="mt-px">
                {move || result_glyph_of(stage.get())}
            </Swap>
            <For each=move || [stage.get()] key=|shown| stage_key_of(*shown) let:shown>
                <p class=RESULT_LINE>{result_line_of(shown)}</p>
            </For>
        </div>
    }
}

/// One face of the request, fading in or out as the other takes its place.
#[component]
fn FaceRow(
    face: &'static str,
    presence: PresenceRow,
    stage: Signal<Stage>,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let is_request = face == REQUEST_FACE;

    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <Show when=move || is_request fallback=move || view! { <ResultLine stage=stage /> }>
                <RequestBody pressed=pressed on_decide=on_decide />
            </Show>
        </div>
    }
}

/// The request resizes into one line that keeps a trace of what the person
/// decided.
#[component]
pub fn PullRequest(
    #[prop(into)] stage: Signal<Stage>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let face = Signal::derive(move || {
        let is_asking = stage.get() == Stage::Asking;
        view_key_of(is_asking)
    });
    let faces = use_swap(face, |face: &&'static str| *face);

    view! {
        <section
            data-request="true"
            tabindex="-1"
            aria-label="Request to open a pull request"
            class=SECTION
        >
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow
                        face=row.item
                        presence=row.presence
                        stage=stage
                        pressed=pressed
                        on_decide=on_decide
                    />
                </For>
            </AnimatedSize>
        </section>
    }
}
