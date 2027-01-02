use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, ChevronDownIcon, ListCollapseIcon};
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: &'static str,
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

fn line_number_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground.opacity(0.7))
        .w_8()
        .flex_shrink_0()
        .pr_1p5()
        .text_right()
        .tabular()
        .select_none()
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn filter_item_look() -> Look {
    Look::new()
        .h_7()
        .gap_1p5()
        .rounded_full()
        .pl_1()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .when_data("pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
        .dark(|look| look.when_data("pressed", |look| look.bg(theme().primary.opacity(0.15))))
}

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

fn status_key_of(status: FileStatus) -> &'static str {
    match status {
        FileStatus::Added => "added",
        FileStatus::Modified => "modified",
        FileStatus::Deleted => "deleted",
        FileStatus::Renamed => "renamed",
    }
}

fn bar_tone_of(block: BarBlock) -> Look {
    match block {
        BarBlock::Added => Look::new().bg(theme().success),
        BarBlock::Removed => Look::new().bg(theme().destructive),
        BarBlock::Neutral => Look::new().bg(theme().foreground.opacity(0.15)),
    }
}

fn line_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new(),
        LineKind::Removed => Look::new().bg(theme().destructive.opacity(0.1)),
        LineKind::Added => Look::new().bg(theme().success.opacity(0.1)),
    }
}

fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Removed => "−",
        LineKind::Added => "+",
    }
}

fn sign_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new().text_color(theme().muted_foreground),
        LineKind::Removed => Look::new().text_color(theme().destructive_ink),
        LineKind::Added => Look::new().text_color(theme().success_foreground),
    }
}

fn spoken_kind_of(kind: LineKind) -> Option<&'static str> {
    match kind {
        LineKind::Same => None,
        LineKind::Removed => Some("Removed: "),
        LineKind::Added => Some("Added: "),
    }
}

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

fn chevron_look_of(is_open: bool) -> Look {
    let turn = chevron_turn_of(is_open);
    cn([chevron_look(), turn])
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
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
        MotionNumber::new().value(value).into_any_element(),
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

struct StatusTile {
    key: Key,
    status: FileStatus,
}

component!(StatusTile);

impl StatusTile {
    #[track_caller]
    pub fn new(status: FileStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let style = Look::new().var("chip", css_color(status_color_of(status)));
        let letter = status_letter_of(status);
        let word = status_word_of(status);
        div()
            .look(cn([
                style,
                Look::new()
                    .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
                    .flex()
                    .size_5()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0))
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD),
            ]))
            .child(
                div()
                    .look(Look::new())
                    .data("aria-hidden", true)
                    .child(letter),
            )
            .child(div().look(Look::new().sr_only()).child(word))
    }
}

fn bar_look_of(block: BarBlock) -> Look {
    let tone = bar_tone_of(block);
    cn([Look::new().size_1p5().rounded(px(2.0)), tone])
}

struct ChangeBar {
    key: Key,
    additions: usize,
    deletions: usize,
}

component!(ChangeBar);

impl ChangeBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            additions: 0,
            deletions: 0,
        }
    }

    pub fn additions(mut self, additions: usize) -> Self {
        self.additions = additions;
        self
    }

    pub fn deletions(mut self, deletions: usize) -> Self {
        self.deletions = deletions;
        self
    }
}

impl RenderOnce for ChangeBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            additions,
            deletions,
            ..
        } = self;

        let blocks = bar_of(additions, deletions);
        let looks: Vec<Look> = blocks.into_iter().map(bar_look_of).collect();
        div()
            .look(Look::new().flex().flex_shrink_0().items_center().gap_0p5())
            .data("aria-hidden", true)
            .children(looks.into_iter().map(|look| div().look(look)))
    }
}

struct FilePath {
    key: Key,
    file: ChangedFile,
}

component!(FilePath);

impl FilePath {
    #[track_caller]
    pub fn new(file: ChangedFile) -> Self {
        Self {
            key: Key::here(),
            file,
        }
    }
}

impl RenderOnce for FilePath {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { file, .. } = self;

        let parts = path_parts_of(file.path);
        let folder = text_of(parts.folder);
        let name = parts.name;
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .items_center()
                    .gap_1()
                    .font_family(MONO)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .when_some(file.previous_path, |parent, previous| {
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .truncate(),
                            )
                            .child(previous),
                    )
                    .child(
                        ArrowRightIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3()
                                .flex_shrink_0(),
                        ),
                    )
            })
            .child(
                html::sentence()
                    .look(Look::new().min_w_0().truncate())
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .when_some(folder, |parent, folder| parent.child(folder)),
                    )
                    .child(name.to_string()),
            )
    }
}

struct CodeLine {
    key: Key,
    line: DiffLine,
}

component!(CodeLine);

impl CodeLine {
    #[track_caller]
    pub fn new(line: DiffLine) -> Self {
        Self {
            key: Key::here(),
            line,
        }
    }
}

impl RenderOnce for CodeLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, .. } = self;

        let look = cn([
            Look::new()
                .flex()
                .min_h_5()
                .items_stretch()
                .pr_3()
                .font_family(MONO)
                .text_xs()
                .line_height(rems(1.25)),
            line_tone_of(line.kind),
        ]);
        let sign_look = cn([
            Look::new()
                .w_4()
                .flex_shrink_0()
                .text_center()
                .select_none(),
            sign_tone_of(line.kind),
        ]);
        let sign = sign_of(line.kind);
        let spoken = spoken_kind_of(line.kind);
        let text = text_of(&line.text);
        div()
            .look(look)
            .child(
                div()
                    .look(line_number_look())
                    .when_some(line.old_number, |parent, number| {
                        parent.child(number.to_string())
                    }),
            )
            .child(
                div()
                    .look(line_number_look())
                    .when_some(line.new_number, |parent, number| {
                        parent.child(number.to_string())
                    }),
            )
            .child(div().look(sign_look).data("aria-hidden", true).child(sign))
            .child(
                div()
                    .look(Look::new().sr_only())
                    .when_some(spoken, |parent, spoken| parent.child(spoken)),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new().whitespace_nowrap(),
                    ]))
                    .when_some(text, |parent, text| parent.child(text)),
            )
    }
}

struct FoldNote {
    key: Key,
    count: usize,
}

component!(FoldNote);

impl FoldNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for FoldNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { count, .. } = self;

        let note = count_of(count, "unchanged line", None);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .bg(theme().foreground.opacity(0.03))
                    .px_3()
                    .py_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(note)
    }
}

fn block_view_of(block: DiffBlock) -> AnyElement {
    if block.kind == BlockKind::Fold {
        let count = block.lines.len();
        return FoldNote::new()
            .key(block.key.clone())
            .count(count)
            .into_any_element();
    }
    div()
        .id(block.key.clone())
        .children(
            block
                .lines
                .into_iter()
                .map(|line| CodeLine::new(line.clone()).key(line.key.clone())),
        )
        .into_any_element()
}

struct FileDiff {
    key: Key,
    lines: Vec<DiffLine>,
    name: &'static str,
}

component!(FileDiff);

impl FileDiff {
    #[track_caller]
    pub fn new(lines: Vec<DiffLine>) -> Self {
        Self {
            key: Key::here(),
            lines,
            name: "",
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for FileDiff {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lines, name, .. } = self;

        let blocks = blocks_of(&lines, 2, 4);
        let label = format!("Changes to {name}");
        html::tag()
            .look(
                Look::new()
                    .overflow_x_scroll()
                    .rounded(theme().radius_md)
                    .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            )
            .role(Role::Region)
            .aria_label(label)
            .tabindex(0)
            .child(
                div()
                    .look(Look::new().flex().w_fit().min_w_full().flex_col())
                    .children(blocks.into_iter().map(|block| block_view_of(block))),
            )
    }
}

struct FileRow {
    key: Key,
    file: ChangedFile,
    is_open: bool,
    on_toggle: EventHandler<()>,
}

component!(FileRow);

impl FileRow {
    #[track_caller]
    pub fn new(file: ChangedFile) -> Self {
        Self {
            key: Key::here(),
            file,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for FileRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            is_open,
            on_toggle,
            ..
        } = self;

        let panel_id = use_id(window, cx);
        let lines = diff_of_file(file);
        let counts = change_counts_of(&lines);
        let parts = path_parts_of(file.path);
        let name = parts.name;
        let added_words = count_of(counts.additions, "addition", None);
        let removed_words = count_of(counts.deletions, "deletion", None);
        let spoken_counts = format!("{added_words}, {removed_words}");
        let own_chevron_look = chevron_look_of(is_open);
        div()
            .look(Look::new().flex().flex_col())
            .child(
                html::button()
                    .look(
                        Look::new()
                            .flex()
                            .h_10()
                            .w_full()
                            .cursor_pointer()
                            .items_center()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .px_2()
                            .text_left()
                            .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .aria_expanded(is_open)
                    .on_click(move |_| on_toggle.call(()))
                    .child(StatusTile::new(file.status))
                    .child(FilePath::new(file))
                    .child(
                        ChangeBar::new()
                            .additions(counts.additions)
                            .deletions(counts.deletions),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_16()
                                    .flex_shrink_0()
                                    .justify_end()
                                    .gap_1p5()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().success_foreground))
                                    .child(format!("+{}", counts.additions)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().destructive_ink))
                                    .child(format!("−{}", counts.deletions)),
                            )
                            .child(div().look(Look::new().sr_only()).child(spoken_counts)),
                    )
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                Fold::new().open(is_open).id(panel_id).child(
                    div().look(Look::new().px_2().pt_1().pb_2()).child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.025))
                                    .rounded(theme().radius_md)
                                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                            )
                            .child(FileDiff::new(lines).name(name)),
                    ),
                ),
            )
    }
}

struct FileItem {
    key: Key,
    file: ChangedFile,
    presence: PresenceRow,
    is_open: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(FileItem);

impl FileItem {
    #[track_caller]
    pub fn new(file: ChangedFile, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            file,
            presence,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for FileItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            presence,
            is_open,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let path = file.path;
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                FileRow::new(file)
                    .is_open(is_open)
                    .on_toggle(move |()| on_toggle.call(path)),
            )
            .carried(presence)
    }
}

fn filter_item_of(files: &'static [ChangedFile], status: FileStatus) -> AnyElement {
    let count = count_with_status(files, status);
    let is_empty = count == 0;
    let word = status_word_of(status);
    ToggleGroupItem::new()
        .look(filter_item_look())
        .value(status_key_of(status))
        .disabled(is_empty)
        .variant(ToggleVariant::Outline)
        .child(StatusTile::new(status))
        .child(word)
        .child(
            div()
                .look(Look::new().text_color(theme().muted_foreground).tabular())
                .child(count.to_string()),
        )
        .into_any_element()
}

fn toggle_path(open_paths: Signal<Vec<&'static str>>, notice: Signal<String>, path: &'static str) {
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
    open_paths: Signal<Vec<&'static str>>,
    notice: Signal<String>,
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
    statuses: Signal<Vec<FileStatus>>,
    notice: Signal<String>,
    values: Vec<String>,
) {
    let next = statuses_from(&values);
    let count = shown_files_of(files, &next).len();
    statuses.set(next);
    let shown = count_of(count, "file", None);
    notice.set(format!("Showing {shown}"));
}

struct ChangeSummary {
    key: Key,
    files: &'static [ChangedFile],
}

component!(ChangeSummary);

impl ChangeSummary {
    #[track_caller]
    pub fn new(files: &'static [ChangedFile]) -> Self {
        Self {
            key: Key::here(),
            files,
        }
    }
}

impl RenderOnce for ChangeSummary {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { files, .. } = self;

        let open_paths = use_signal(window, cx, Vec::<&'static str>::new);
        let statuses = use_signal(window, cx, Vec::<FileStatus>::new);
        let notice = use_signal(window, cx, String::new);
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
            window,
            cx,
            &shown_files,
            |file: &ChangedFile| file.path,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let file_count = count_of(files.len(), "file", None);
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Changed files")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_1(),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().min_w_0().flex_1().text_size(px(13.0)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(format!("{file_count} changed")),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .ml_2()
                                            .font_family(MONO)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().text_color(theme().success_foreground),
                                            )
                                            .child(format!("+{}", totals.additions)),
                                    )
                                    .child(" ")
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().destructive_ink))
                                            .child(format!("−{}", totals.deletions)),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let notice = notice.clone();
                                let open_paths = open_paths.clone();
                                move |_| {
                                    toggle_all_paths(
                                        open_paths,
                                        notice,
                                        is_all_open,
                                        shown_paths.clone(),
                                    )
                                }
                            })
                            .disabled(!has_shown)
                            .child(ListCollapseIcon::new())
                            .child(
                                Swap::new()
                                    .swap_key(expand_label)
                                    .content(move || expand_label),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2().px_1())
                    .child(
                        ToggleGroup::new()
                            .look(Look::new().flex_wrap().gap_1())
                            .aria_label("Filter by status")
                            .multiple(true)
                            .value(chosen_keys)
                            .on_value_change({
                                let files = files;
                                let notice = notice.clone();
                                move |values: Vec<String>| {
                                    change_statuses(files, statuses, notice, values)
                                }
                            })
                            .size(ToggleSize::Sm)
                            .children(
                                STATUSES
                                    .into_iter()
                                    .map(|status| filter_item_of(files, status)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(WordRoll::new().words(words)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        FileItem::new(row.item, row.presence)
                            .key(row.key)
                            .is_open(open.contains(&row.key))
                            .on_toggle({
                                let notice = notice.clone();
                                let open_paths = open_paths.clone();
                                move |path| toggle_path(open_paths, notice, path)
                            })
                    })),
            )
            .when(!has_shown, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_1()
                                .py_4()
                                .text_center()
                                .text_size(px(13.0)),
                        )
                        .child("No file has this status"),
                )
            })
            .child(LiveRegion::new().message(notice()))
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

pub struct Review06 {
    key: Key,
}

component!(Review06);
ndekoui_gpui::default_new!(Review06);

#[allow(dead_code)]
impl Review06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .max_w(rems(44.0))
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(ChangeSummary::new(FILES))
    }
}
