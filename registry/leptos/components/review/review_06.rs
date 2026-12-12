use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, ChevronDownIcon, ListCollapseIcon};
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::diff::{
    BlockKind, ChangeCounts, DiffBlock, DiffLine, LineKind, blocks_of, change_counts_of,
    line_diff_of,
};
use super::parts::path_parts::path_parts_of;

/// What an agent did to a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
}

/// One file an agent changed, with both versions of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: &'static str,
    /// For a renamed file, where it lived before.
    pub previous_path: Option<&'static str>,
    pub status: FileStatus,
    pub before: &'static str,
    pub after: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BarBlock {
    Added,
    Removed,
    Neutral,
}

const STATUSES: [FileStatus; 4] = [
    FileStatus::Added,
    FileStatus::Modified,
    FileStatus::Deleted,
    FileStatus::Renamed,
];

const BAR_SIZE: usize = 5;

const LINE_NUMBER: &str =
    "text-muted-foreground/70 w-8 shrink-0 pe-1.5 text-end tabular-nums select-none";

const CHEVRON: &str = "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const FILTER_ITEM: &str = "data-pressed:bg-primary/10 data-pressed:text-primary-ink dark:data-pressed:bg-primary/15 h-7 gap-1.5 rounded-full ps-1 pe-2.5 text-xs";

fn status_letter_of(status: FileStatus) -> &'static str {
    match status {
        FileStatus::Added => "A",
        FileStatus::Modified => "M",
        FileStatus::Deleted => "D",
        FileStatus::Renamed => "R",
    }
}

fn status_word_of(status: FileStatus) -> &'static str {
    match status {
        FileStatus::Added => "Added",
        FileStatus::Modified => "Modified",
        FileStatus::Deleted => "Deleted",
        FileStatus::Renamed => "Renamed",
    }
}

fn status_color_of(status: FileStatus) -> &'static str {
    match status {
        FileStatus::Added => "var(--success)",
        FileStatus::Modified => "var(--info)",
        FileStatus::Deleted => "var(--destructive)",
        FileStatus::Renamed => "var(--warning)",
    }
}

/// The value of a status in the filter group.
fn status_key_of(status: FileStatus) -> &'static str {
    match status {
        FileStatus::Added => "added",
        FileStatus::Modified => "modified",
        FileStatus::Deleted => "deleted",
        FileStatus::Renamed => "renamed",
    }
}

fn bar_tone_of(block: BarBlock) -> &'static str {
    match block {
        BarBlock::Added => "bg-success",
        BarBlock::Removed => "bg-destructive",
        BarBlock::Neutral => "bg-foreground/15",
    }
}

fn line_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Removed => "bg-destructive/10",
        LineKind::Added => "bg-success/10",
    }
}

fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Removed => "−",
        LineKind::Added => "+",
    }
}

fn sign_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "text-muted-foreground",
        LineKind::Removed => "text-destructive-ink",
        LineKind::Added => "text-success-foreground",
    }
}

/// What screen readers hear before a changed line; nothing for a kept one.
fn spoken_kind_of(kind: LineKind) -> Option<&'static str> {
    match kind {
        LineKind::Same => None,
        LineKind::Removed => Some("Removed: "),
        LineKind::Added => Some("Added: "),
    }
}

/// A text to draw, or none when it is empty, as React draws nothing then.
fn text_of(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text.to_string())
}

fn lines_of_text(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split('\n').collect()
}

fn diff_of_file(file: ChangedFile) -> Vec<DiffLine> {
    let before = lines_of_text(file.before);
    let after = lines_of_text(file.after);
    line_diff_of(&before, &after)
}

fn block_at(index: usize, added_blocks: usize, removed_blocks: usize) -> BarBlock {
    if index < added_blocks {
        return BarBlock::Added;
    }
    let removed_end = added_blocks + removed_blocks;
    if index < removed_end {
        return BarBlock::Removed;
    }
    BarBlock::Neutral
}

/// Five blocks shared between additions and deletions; a change under five
/// lines leaves the rest grey.
fn bar_of(additions: usize, deletions: usize) -> Vec<BarBlock> {
    let total = additions + deletions;
    let filled = BAR_SIZE.min(total);
    let divisor = total.max(1) as f64;
    let share = additions as f64 / divisor;
    let added_share = share * filled as f64;
    let added_blocks = added_share.round() as usize;
    let removed_blocks = filled - added_blocks;
    let indexes = 0..BAR_SIZE;
    indexes
        .map(|index| block_at(index, added_blocks, removed_blocks))
        .collect()
}

fn chevron_class_of(is_open: bool) -> String {
    let turn = chevron_turn_of(is_open);
    cn(&[CHEVRON, turn])
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn totals_of(files: &[ChangedFile]) -> ChangeCounts {
    let mut additions = 0;
    let mut deletions = 0;
    for file in files {
        let lines = diff_of_file(*file);
        let counts = change_counts_of(&lines);
        additions += counts.additions;
        deletions += counts.deletions;
    }
    ChangeCounts {
        additions,
        deletions,
    }
}

fn count_with_status(files: &[ChangedFile], status: FileStatus) -> usize {
    files.iter().filter(|file| file.status == status).count()
}

fn is_shown_by(file: &ChangedFile, statuses: &[FileStatus]) -> bool {
    if statuses.is_empty() {
        return true;
    }
    statuses.contains(&file.status)
}

fn shown_files_of(files: &[ChangedFile], statuses: &[FileStatus]) -> Vec<ChangedFile> {
    let shown = files.iter().filter(|file| is_shown_by(file, statuses));
    shown.copied().collect()
}

fn is_all_open_of(shown: &[ChangedFile], open_paths: &[&str]) -> bool {
    shown.iter().all(|file| open_paths.contains(&file.path))
}

fn shown_words_of(shown: Memo<usize>, total: usize) -> Vec<WordRollWord> {
    let count = shown.get();
    let value = Signal::derive(move || shown.get() as f64);
    let count_word = WordRollWord::node("shown", count.to_string(), move || {
        view! { <MotionNumber value=value /> }
    });
    let noun = noun_of(total, "file", None);
    if count == total {
        return vec!["All".into(), count_word, noun.into(), "shown".into()];
    }
    vec![
        "Showing".into(),
        count_word,
        "of".into(),
        total.to_string().into(),
        noun.into(),
    ]
}

fn expand_label_of(is_all_open: bool) -> &'static str {
    if is_all_open {
        return "Collapse all";
    }
    "Expand all"
}

fn is_chosen(values: &[String], status: FileStatus) -> bool {
    let key = status_key_of(status);
    values.iter().any(|value| value == key)
}

fn statuses_from(values: &[String]) -> Vec<FileStatus> {
    let chosen = STATUSES
        .into_iter()
        .filter(|status| is_chosen(values, *status));
    chosen.collect()
}

fn status_keys_of(statuses: &[FileStatus]) -> Vec<String> {
    let keys = statuses.iter().map(|status| status_key_of(*status));
    keys.map(str::to_string).collect()
}

#[component]
fn StatusTile(status: FileStatus) -> impl IntoView {
    let style = format!("--chip:{}", status_color_of(status));
    view! {
        <span
            style=style
            class="chip-3d inline-flex size-5 shrink-0 items-center justify-center rounded-[5px] font-mono text-[11px] font-semibold"
        >
            <span aria-hidden="true">{status_letter_of(status)}</span>
            <span class="sr-only">{status_word_of(status)}</span>
        </span>
    }
}

#[component]
fn ChangeBar(additions: usize, deletions: usize) -> impl IntoView {
    let blocks = bar_of(additions, deletions);
    let cells = blocks
        .into_iter()
        .map(|block| {
            let class = cn(&["size-1.5 rounded-[2px]", bar_tone_of(block)]);
            view! { <span class=class></span> }
        })
        .collect_view();
    view! {
        <span aria-hidden="true" class="flex shrink-0 items-center gap-0.5">
            {cells}
        </span>
    }
}

#[component]
fn FilePath(file: ChangedFile) -> impl IntoView {
    let parts = path_parts_of(file.path);
    let folder = text_of(parts.folder);
    let name = parts.name;
    let previous = file.previous_path.map(|previous| {
        view! {
            <span class="text-muted-foreground min-w-0 truncate">{previous}</span>
            <ArrowRightIcon class="text-muted-foreground size-3 shrink-0" />
        }
    });
    view! {
        <span class="flex min-w-0 flex-1 items-center gap-1 font-mono text-xs">
            {previous}
            <span class="min-w-0 truncate">
                <span class="text-muted-foreground">{folder}</span>
                {name}
            </span>
        </span>
    }
}

#[component]
fn CodeLine(line: DiffLine) -> impl IntoView {
    let class = cn(&[
        "flex min-h-5 items-stretch pe-3 font-mono text-xs leading-5",
        line_tone_of(line.kind),
    ]);
    let sign_class = cn(&[
        "w-4 shrink-0 text-center select-none",
        sign_tone_of(line.kind),
    ]);
    let spoken = spoken_kind_of(line.kind);
    let text = text_of(&line.text);
    view! {
        <div class=class>
            <span class=LINE_NUMBER>{line.old_number}</span>
            <span class=LINE_NUMBER>{line.new_number}</span>
            <span aria-hidden="true" class=sign_class>
                {sign_of(line.kind)}
            </span>
            <span class="sr-only">{spoken}</span>
            <code class="whitespace-pre">{text}</code>
        </div>
    }
}

#[component]
fn FoldNote(count: usize) -> impl IntoView {
    let note = count_of(count, "unchanged line", None);
    view! { <p class="text-muted-foreground bg-foreground/[0.03] px-3 py-1 text-xs">{note}</p> }
}

fn block_view_of(block: DiffBlock) -> AnyView {
    if block.kind == BlockKind::Fold {
        let count = block.lines.len();
        return view! { <FoldNote count=count /> }.into_any();
    }
    let lines = block
        .lines
        .into_iter()
        .map(|line| view! { <CodeLine line=line /> })
        .collect_view();
    view! { <div>{lines}</div> }.into_any()
}

#[component]
fn FileDiff(lines: Vec<DiffLine>, name: &'static str) -> impl IntoView {
    let blocks = blocks_of(&lines, 2, 4);
    let label = format!("Changes to {name}");
    let shown = blocks.into_iter().map(block_view_of).collect_view();
    view! {
        <div
            role="region"
            aria-label=label
            tabindex="0"
            class="focus-visible:ring-ring/25 overflow-x-auto rounded-md outline-none focus-visible:ring-[3px]"
        >
            <div class="flex w-max min-w-full flex-col">{shown}</div>
        </div>
    }
}

/// A file's row, a button that unfolds its diff below it.
#[component]
fn FileRow(
    file: ChangedFile,
    #[prop(into)] is_open: Signal<bool>,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let panel_id = use_id();
    let controls = panel_id.clone();
    let lines = diff_of_file(file);
    let counts = change_counts_of(&lines);
    let parts = path_parts_of(file.path);
    let name = parts.name;
    let added_words = count_of(counts.additions, "addition", None);
    let removed_words = count_of(counts.deletions, "deletion", None);
    let spoken_counts = format!("{added_words}, {removed_words}");
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    let expanded = move || is_open.get().to_string();
    let toggle = move |_: ev::MouseEvent| on_toggle.run(());
    view! {
        <div class="flex flex-col">
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=controls
                on:click=toggle
                class="hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-10 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2 text-start outline-none focus-visible:ring-[3px]"
            >
                <StatusTile status=file.status />
                <FilePath file=file />
                <ChangeBar additions=counts.additions deletions=counts.deletions />
                <span class="flex w-16 shrink-0 justify-end gap-1.5 font-mono text-xs tabular-nums">
                    <span class="text-success-foreground">"+" {counts.additions}</span>
                    <span class="text-destructive-ink">"−" {counts.deletions}</span>
                    <span class="sr-only">{spoken_counts}</span>
                </span>
                <ChevronDownIcon class=chevron_class />
            </button>
            <Fold open=is_open id=panel_id>
                <div class="px-2 pt-1 pb-2">
                    <div class="bg-foreground/[0.025] dark:bg-foreground/[0.04] rounded-md">
                        <FileDiff lines=lines name=name />
                    </div>
                </div>
            </Fold>
        </div>
    }
}

/// A row of the list, entering and leaving as the filter changes.
#[component]
fn FileItem(
    file: ChangedFile,
    presence: PresenceRow,
    open_paths: RwSignal<Vec<&'static str>>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let path = file.path;
    let is_open = Signal::derive(move || open_paths.with(|open| open.contains(&path)));
    let toggle = Callback::new(move |()| on_toggle.run(path));
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <FileRow file=file is_open=is_open on_toggle=toggle />
        </li>
    }
}

fn filter_item_of(files: &'static [ChangedFile], status: FileStatus) -> impl IntoView {
    let count = count_with_status(files, status);
    let is_empty = count == 0;
    view! {
        <ToggleGroupItem
            value=status_key_of(status)
            disabled=is_empty
            variant=ToggleVariant::Outline
            class=FILTER_ITEM
        >
            <StatusTile status=status />
            {status_word_of(status)}
            <span class="text-muted-foreground tabular-nums">{count}</span>
        </ToggleGroupItem>
    }
}

/// Every changed file with its counts, filtered by status, each unfolding
/// its own diff.
#[component]
fn ChangeSummary(files: &'static [ChangedFile]) -> impl IntoView {
    let open_paths = RwSignal::new(Vec::<&'static str>::new());
    let statuses = RwSignal::new(Vec::<FileStatus>::new());
    let notice = RwSignal::new(String::new());
    let totals = totals_of(files);
    let shown_files = Memo::new(move |_| statuses.with(|chosen| shown_files_of(files, chosen)));
    let shown_count = Memo::new(move |_| shown_files.with(Vec::len));
    let is_all_open = Memo::new(move |_| {
        let shown = shown_files.get();
        open_paths.with(|open| is_all_open_of(&shown, open))
    });
    let has_no_shown = move || shown_count.get() == 0;
    let expand_label = Signal::derive(move || expand_label_of(is_all_open.get()).to_string());
    let words = Signal::derive(move || shown_words_of(shown_count, files.len()));
    let chosen_keys = Signal::derive(move || statuses.with(|chosen| status_keys_of(chosen)));
    let rows = use_presence_list(
        shown_files,
        |file: &ChangedFile| file.path,
        PresenceMode::Sync,
    );
    let toggle = move |path: &'static str| {
        let is_open = open_paths.with(|open| open.contains(&path));
        let parts = path_parts_of(path);
        let name = parts.name;
        if is_open {
            open_paths.update(|open| open.retain(|kept| *kept != path));
            notice.set(format!("{name} folded"));
            return;
        }
        open_paths.update(|open| open.push(path));
        notice.set(format!("{name} opened"));
    };
    let on_toggle = Callback::new(toggle);
    let toggle_all = move |_: ev::MouseEvent| {
        if is_all_open.get_untracked() {
            open_paths.set(Vec::new());
            notice.set("Every file folded".to_string());
            return;
        }
        let shown = shown_files.get_untracked();
        let paths = shown.iter().map(|file| file.path).collect();
        open_paths.set(paths);
        notice.set("Every shown file opened".to_string());
    };
    let change_statuses = move |values: Vec<String>| {
        let next = statuses_from(&values);
        let count = shown_files_of(files, &next).len();
        statuses.set(next);
        let shown = count_of(count, "file", None);
        notice.set(format!("Showing {shown}"));
    };
    let file_count = count_of(files.len(), "file", None);
    let filter_items = move || {
        let items = STATUSES
            .into_iter()
            .map(move |status| filter_item_of(files, status));
        items.collect_view()
    };
    view! {
        <section aria-label="Changed files" class="flex flex-col gap-3">
            <header class="flex flex-wrap items-center gap-x-3 gap-y-2 px-1">
                <p class="min-w-0 flex-1 text-[13px]">
                    <span class="font-medium">{file_count} " changed"</span>
                    <span class="ms-2 font-mono text-xs tabular-nums">
                        <span class="text-success-foreground">"+" {totals.additions}</span>
                        " "
                        <span class="text-destructive-ink">"−" {totals.deletions}</span>
                    </span>
                </p>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=toggle_all
                    disabled=Signal::derive(has_no_shown)
                    class="text-muted-foreground"
                >
                    <ListCollapseIcon />
                    <Swap swap_key=expand_label>{move || expand_label.get()}</Swap>
                </Button>
            </header>
            <div class="flex flex-wrap items-center gap-2 px-1">
                <ToggleGroup
                    attr:aria-label="Filter by status"
                    multiple=true
                    value=chosen_keys
                    on_value_change=change_statuses
                    size=ToggleSize::Sm
                    class="flex-wrap gap-1"
                >
                    {filter_items}
                </ToggleGroup>
            </div>
            <p class="text-muted-foreground px-1 text-xs">
                <WordRoll words=words />
            </p>
            <ul class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <FileItem
                        file=row.item
                        presence=row.presence
                        open_paths=open_paths
                        on_toggle=on_toggle
                    />
                </For>
            </ul>
            <Show when=has_no_shown>
                <p class="text-muted-foreground px-1 py-4 text-center text-[13px]">
                    "No file has this status"
                </p>
            </Show>
            <LiveRegion message=notice />
        </section>
    }
}

const FILES: &[ChangedFile] = &[
    ChangedFile {
        path: "src/billing/pallet-fee.ts",
        previous_path: None,
        status: FileStatus::Modified,
        before: r#"import { tierFor } from './tiers';

export function palletFee(order: Order) {
  const tier = tierFor(order.pallets);
  return money(order.pallets * TIER_RATES[tier]);
}"#,
        after: r#"import { FLAT_FROM_PALLETS, tierFor } from './pallet-tiers';

export const FLAT_FEE_EUR = 18.4;

export function palletFee(order: Order) {
  if (order.pallets >= FLAT_FROM_PALLETS) {
    return money(order.pallets * FLAT_FEE_EUR);
  }
  const tier = tierFor(order.pallets);
  return money(order.pallets * TIER_RATES[tier]);
}"#,
    },
    ChangedFile {
        path: "src/billing/pallet-fee.test.ts",
        previous_path: None,
        status: FileStatus::Added,
        before: "",
        after: r#"import { palletFee } from './pallet-fee';

test('bills 40 pallets at the flat fee', () => {
  const fee = palletFee({ pallets: 40, date: '2026-10-02' });
  expect(fee.amount).toBe(736);
});

test('keeps the tiers under 40 pallets', () => {
  const fee = palletFee({ pallets: 10, date: '2026-10-02' });
  expect(fee.amount).toBe(159);
});"#,
    },
    ChangedFile {
        path: "src/billing/pallet-tiers.ts",
        previous_path: Some("src/billing/tiers.ts"),
        status: FileStatus::Renamed,
        before: r#"export const TIER_LIMITS = [10, 25];

export function tierFor(pallets: number) {
  return TIER_LIMITS.filter((limit) => pallets > limit).length;
}"#,
        after: r#"export const TIER_LIMITS = [10, 25];
export const FLAT_FROM_PALLETS = 40;

export function tierFor(pallets: number) {
  return TIER_LIMITS.filter((limit) => pallets > limit).length;
}"#,
    },
    ChangedFile {
        path: "src/orders/checkout.ts",
        previous_path: None,
        status: FileStatus::Modified,
        before: r#"export function shippingOf(cart: Cart) {
  const pallets = cart.lines.length;
  return palletFee({ pallets, date: cart.date });
}"#,
        after: r#"export function shippingOf(cart: Cart) {
  const pallets = palletsOf(cart);
  return palletFee({ pallets, date: cart.date });
}"#,
    },
    ChangedFile {
        path: "src/billing/legacy-fee.ts",
        previous_path: None,
        status: FileStatus::Deleted,
        before: r#"import { palletFee } from './pallet-fee';

/** @deprecated Use palletFee. */
export const legacyPalletFee = palletFee;"#,
        after: "",
    },
    ChangedFile {
        path: "docs/pricing.md",
        previous_path: None,
        status: FileStatus::Modified,
        before: r#"## Pallet fees

Every order is billed by tier, from 15.90 EUR per pallet."#,
        after: r#"## Pallet fees

From 1 October, orders of 40 pallets or more pay a flat 18.40 EUR per pallet.
Smaller orders are billed by tier, from 15.90 EUR per pallet."#,
    },
];

/// Every file an agent changed with a status tile, a five-block bar and
/// counts, filtered by status, each row unfolding its own diff.
#[component]
pub fn Review06() -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border w-full max-w-[44rem] rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <ChangeSummary files=FILES />
        </div>
    }
}
