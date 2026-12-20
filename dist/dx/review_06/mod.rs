use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, ChevronDownIcon, ListCollapseIcon};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::{WordRoll, WordRollWord};
use crate::components::motion_presets::row_presence_of;
use crate::components::words::{count_of, noun_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::{Fold, Swap};
use crate::components::live_region::LiveRegion;
use crate::components::toggle::{ToggleSize, ToggleVariant};
use crate::components::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::parts::diff::{
    BlockKind, ChangeCounts, DiffBlock, DiffLine, LineKind, blocks_of, change_counts_of,
    line_diff_of,
};
use self::parts::path_parts::path_parts_of;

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

fn shown_words_of(count: usize, total: usize) -> Vec<WordRollWord> {
    let value = count as f64;
    let count_word = WordRollWord::node(
        "shown",
        count.to_string(),
        rsx! {
            MotionNumber { value }
        },
    );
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
fn StatusTile(status: FileStatus) -> Element {
    let style = format!("--chip:{}", status_color_of(status));
    let letter = status_letter_of(status);
    let word = status_word_of(status);
    rsx! {
        span {
            style,
            class: "chip-3d inline-flex size-5 shrink-0 items-center justify-center rounded-[5px] font-mono text-[11px] font-semibold",
            span { aria_hidden: "true", "{letter}" }
            span { class: "sr-only", "{word}" }
        }
    }
}

fn bar_class_of(block: BarBlock) -> String {
    let tone = bar_tone_of(block);
    cn(&["size-1.5 rounded-[2px]", tone])
}

#[component]
fn ChangeBar(additions: usize, deletions: usize) -> Element {
    let blocks = bar_of(additions, deletions);
    let classes: Vec<String> = blocks.into_iter().map(bar_class_of).collect();
    rsx! {
        span { aria_hidden: "true", class: "flex shrink-0 items-center gap-0.5",
            for class in classes {
                span { class }
            }
        }
    }
}

#[component]
fn FilePath(file: ChangedFile) -> Element {
    let parts = path_parts_of(file.path);
    let folder = text_of(parts.folder);
    let name = parts.name;
    rsx! {
        span { class: "flex min-w-0 flex-1 items-center gap-1 font-mono text-xs",
            if let Some(previous) = file.previous_path {
                span { class: "text-muted-foreground min-w-0 truncate", "{previous}" }
                ArrowRightIcon { class: "text-muted-foreground size-3 shrink-0" }
            }
            span { class: "min-w-0 truncate",
                span { class: "text-muted-foreground",
                    if let Some(folder) = folder {
                        "{folder}"
                    }
                }
                "{name}"
            }
        }
    }
}

#[component]
fn CodeLine(line: DiffLine) -> Element {
    let class = cn(&[
        "flex min-h-5 items-stretch pe-3 font-mono text-xs leading-5",
        line_tone_of(line.kind),
    ]);
    let sign_class = cn(&[
        "w-4 shrink-0 text-center select-none",
        sign_tone_of(line.kind),
    ]);
    let sign = sign_of(line.kind);
    let spoken = spoken_kind_of(line.kind);
    let text = text_of(&line.text);
    rsx! {
        div { class,
            span { class: LINE_NUMBER,
                if let Some(number) = line.old_number {
                    "{number}"
                }
            }
            span { class: LINE_NUMBER,
                if let Some(number) = line.new_number {
                    "{number}"
                }
            }
            span { aria_hidden: "true", class: sign_class, "{sign}" }
            span { class: "sr-only",
                if let Some(spoken) = spoken {
                    "{spoken}"
                }
            }
            code { class: "whitespace-pre",
                if let Some(text) = text {
                    "{text}"
                }
            }
        }
    }
}

#[component]
fn FoldNote(count: usize) -> Element {
    let note = count_of(count, "unchanged line", None);
    rsx! {
        p { class: "text-muted-foreground bg-foreground/[0.03] px-3 py-1 text-xs",
            "{note}"
        }
    }
}

fn block_view_of(block: DiffBlock) -> Element {
    if block.kind == BlockKind::Fold {
        let count = block.lines.len();
        return rsx! {
            FoldNote { key: "{block.key}", count }
        };
    }
    rsx! {
        div { key: "{block.key}",
            for line in block.lines {
                CodeLine { key: "{line.key}", line: line.clone() }
            }
        }
    }
}

#[component]
fn FileDiff(lines: Vec<DiffLine>, name: &'static str) -> Element {
    let blocks = blocks_of(&lines, 2, 4);
    let label = format!("Changes to {name}");
    rsx! {
        div {
            role: "region",
            aria_label: label,
            tabindex: "0",
            class: "focus-visible:ring-ring/25 overflow-x-auto rounded-md outline-none focus-visible:ring-[3px]",
            div { class: "flex w-max min-w-full flex-col",
                for block in blocks {
                    {block_view_of(block)}
                }
            }
        }
    }
}

/// A file's row, a button that unfolds its diff below it.
#[component]
fn FileRow(file: ChangedFile, is_open: bool, on_toggle: EventHandler<()>) -> Element {
    let panel_id = use_id();
    let controls = panel_id.clone();
    let lines = diff_of_file(file);
    let counts = change_counts_of(&lines);
    let parts = path_parts_of(file.path);
    let name = parts.name;
    let added_words = count_of(counts.additions, "addition", None);
    let removed_words = count_of(counts.deletions, "deletion", None);
    let spoken_counts = format!("{added_words}, {removed_words}");
    let chevron_class = chevron_class_of(is_open);
    rsx! {
        div { class: "flex flex-col",
            button {
                r#type: "button",
                aria_expanded: "{is_open}",
                aria_controls: controls,
                onclick: move |_| on_toggle.call(()),
                class: "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-10 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2 text-start outline-none focus-visible:ring-[3px]",
                StatusTile { status: file.status }
                FilePath { file }
                ChangeBar { additions: counts.additions, deletions: counts.deletions }
                span { class: "flex w-16 shrink-0 justify-end gap-1.5 font-mono text-xs tabular-nums",
                    span { class: "text-success-foreground", "+{counts.additions}" }
                    span { class: "text-destructive-ink", "−{counts.deletions}" }
                    span { class: "sr-only", "{spoken_counts}" }
                }
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open: is_open, id: panel_id,
                div { class: "px-2 pt-1 pb-2",
                    div { class: "bg-foreground/[0.025] dark:bg-foreground/[0.04] rounded-md",
                        FileDiff { lines, name }
                    }
                }
            }
        }
    }
}

/// A row of the list, entering and leaving as the filter changes.
#[component]
fn FileItem(
    file: ChangedFile,
    presence: PresenceRow,
    is_open: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let path = file.path;
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            FileRow {
                file,
                is_open,
                on_toggle: move |()| on_toggle.call(path),
            }
        }
    }
}

fn filter_item_of(files: &'static [ChangedFile], status: FileStatus) -> Element {
    let count = count_with_status(files, status);
    let is_empty = count == 0;
    let word = status_word_of(status);
    rsx! {
        ToggleGroupItem {
            value: status_key_of(status),
            disabled: is_empty,
            variant: ToggleVariant::Outline,
            class: FILTER_ITEM,
            StatusTile { status }
            "{word}"
            span { class: "text-muted-foreground tabular-nums", "{count}" }
        }
    }
}

fn toggle_path(
    mut open_paths: Signal<Vec<&'static str>>,
    mut notice: Signal<String>,
    path: &'static str,
) {
    let is_open = open_paths.peek().contains(&path);
    let parts = path_parts_of(path);
    let name = parts.name;
    if is_open {
        open_paths.with_mut(|open| open.retain(|kept| *kept != path));
        notice.set(format!("{name} folded"));
        return;
    }
    open_paths.with_mut(|open| open.push(path));
    notice.set(format!("{name} opened"));
}

fn toggle_all_paths(
    mut open_paths: Signal<Vec<&'static str>>,
    mut notice: Signal<String>,
    is_all_open: bool,
    shown_paths: Vec<&'static str>,
) {
    if is_all_open {
        open_paths.set(Vec::new());
        notice.set("Every file folded".to_string());
        return;
    }
    open_paths.set(shown_paths);
    notice.set("Every shown file opened".to_string());
}

fn change_statuses(
    files: &[ChangedFile],
    mut statuses: Signal<Vec<FileStatus>>,
    mut notice: Signal<String>,
    values: Vec<String>,
) {
    let next = statuses_from(&values);
    let count = shown_files_of(files, &next).len();
    statuses.set(next);
    let shown = count_of(count, "file", None);
    notice.set(format!("Showing {shown}"));
}

/// Every changed file with its counts, filtered by status, each unfolding
/// its own diff.
#[component]
fn ChangeSummary(files: &'static [ChangedFile]) -> Element {
    let open_paths = use_signal(Vec::<&'static str>::new);
    let statuses = use_signal(Vec::<FileStatus>::new);
    let notice = use_signal(String::new);
    let totals = totals_of(files);
    let chosen = statuses();
    let shown_files = shown_files_of(files, &chosen);
    let open = open_paths();
    let is_all_open = is_all_open_of(&shown_files, &open);
    let has_shown = !shown_files.is_empty();
    let expand_label = expand_label_of(is_all_open);
    let words = shown_words_of(shown_files.len(), files.len());
    let chosen_keys = status_keys_of(&chosen);
    let shown_paths: Vec<&'static str> = shown_files.iter().map(|file| file.path).collect();
    let list = use_presence_list(
        &shown_files,
        |file: &ChangedFile| file.path,
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let file_count = count_of(files.len(), "file", None);
    rsx! {
        section { aria_label: "Changed files", class: "flex flex-col gap-3",
            header { class: "flex flex-wrap items-center gap-x-3 gap-y-2 px-1",
                p { class: "min-w-0 flex-1 text-[13px]",
                    span { class: "font-medium", "{file_count} changed" }
                    span { class: "ms-2 font-mono text-xs tabular-nums",
                        span { class: "text-success-foreground", "+{totals.additions}" }
                        " "
                        span { class: "text-destructive-ink", "−{totals.deletions}" }
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| toggle_all_paths(open_paths, notice, is_all_open, shown_paths.clone()),
                    disabled: !has_shown,
                    class: "text-muted-foreground",
                    ListCollapseIcon {}
                    Swap { swap_key: expand_label, "{expand_label}" }
                }
            }
            div { class: "flex flex-wrap items-center gap-2 px-1",
                ToggleGroup {
                    aria_label: "Filter by status",
                    multiple: true,
                    value: chosen_keys,
                    on_value_change: move |values: Vec<String>| change_statuses(files, statuses, notice, values),
                    size: ToggleSize::Sm,
                    class: "flex-wrap gap-1",
                    for status in STATUSES {
                        {filter_item_of(files, status)}
                    }
                }
            }
            p { class: "text-muted-foreground px-1 text-xs",
                WordRoll { words }
            }
            ul { class: "flex flex-col",
                for row in rows {
                    FileItem {
                        key: "{row.key}",
                        file: row.item,
                        presence: row.presence,
                        is_open: open.contains(&row.key),
                        on_toggle: move |path| toggle_path(open_paths, notice, path),
                    }
                }
            }
            if !has_shown {
                p { class: "text-muted-foreground px-1 py-4 text-center text-[13px]",
                    "No file has this status"
                }
            }
            LiveRegion { message: notice() }
        }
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
pub fn Review06() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border w-full max-w-[44rem] rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            ChangeSummary { files: FILES }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
