use std::borrow::Cow;

use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::RefreshCwIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

use super::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use super::parts::copy_button::CopyButton;
use super::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::motion::{SwapKind, swap_variants_of};
use super::parts::people::TEAM_NAME;
use super::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ExpiryOption {
    value: &'static str,
    label: &'static str,
    line: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct InviteLink {
    token: &'static str,
    code: [&'static str; 2],
}

const LINK_BASE: &str = "https://lattice.example/join/";

const LINKS: [InviteLink; 3] = [
    InviteLink {
        token: "7q4m-92kd-h3xa",
        code: ["7Q4M", "92KD"],
    },
    InviteLink {
        token: "p5zr-wb81-c6tn",
        code: ["P5ZR", "WB81"],
    },
    InviteLink {
        token: "k2vf-ye47-m9qd",
        code: ["K2VF", "YE47"],
    },
];

const EXPIRY_OPTIONS: [ExpiryOption; 4] = [
    ExpiryOption {
        value: "1",
        label: "1 day",
        line: "The link stops working tomorrow",
    },
    ExpiryOption {
        value: "7",
        label: "7 days",
        line: "The link stops working on Nov 12",
    },
    ExpiryOption {
        value: "30",
        label: "30 days",
        line: "The link stops working on Dec 5",
    },
    ExpiryOption {
        value: "never",
        label: "Never",
        line: "The link works until you reset it",
    },
];

const FIRST_EXPIRY: &str = "7";

const QR_MODULES: i32 = 25;

const QR_QUIET_ZONE: i32 = 2;

const FINDER_SIZE: i32 = 7;

const QR_VIEWBOX_SIZE: i32 = QR_MODULES + QR_QUIET_ZONE * 2;

const HASH_OFFSET: u32 = 2_166_136_261;

const HASH_PRIME: u32 = 16_777_619;

const RANDOM_RANGE: f64 = 4_294_967_296.0;

const DARK_THRESHOLD: f64 = 0.52;

const RESET_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Reset link"),
    working: Cow::Borrowed("Resetting"),
    done: Cow::Borrowed("New link ready"),
};

fn qr_frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .size_40()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn code_part_look() -> Look {
    Look::new()
        .keycap_3d()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .font_family(MONO)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn scan_panel_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .rounded(theme().radius_xl)
        .px_4()
        .py_5()
        .text_center()
}

fn hash_of(text: &str) -> u32 {
    let mut hash = HASH_OFFSET;
    for character in text.chars() {
        let mut units = [0_u16; 2];
        let encoded = character.encode_utf16(&mut units);
        let code = u32::from(encoded[0]);
        hash ^= code;
        hash = hash.wrapping_mul(HASH_PRIME);
    }
    hash
}

#[derive(Clone)]
struct RandomStream {
    state: u32,
}

impl RandomStream {
    fn of(seed: u32) -> Self {
        let state = seed.max(1);
        Self { state }
    }

    fn next(&mut self) -> f64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        f64::from(self.state) / RANDOM_RANGE
    }
}

fn finder_origin_of(row: i32, column: i32) -> Option<(i32, i32)> {
    let far = QR_MODULES - FINDER_SIZE;
    let is_top = row < FINDER_SIZE + 1;
    let is_left = column < FINDER_SIZE + 1;
    let is_bottom = row >= far - 1;
    let is_right = column >= far - 1;
    let is_top_left = is_top && is_left;
    let is_top_right = is_top && is_right;
    let is_bottom_left = is_bottom && is_left;
    if is_top_left {
        return Some((0, 0));
    }
    if is_top_right {
        return Some((0, far));
    }
    if is_bottom_left {
        return Some((far, 0));
    }
    None
}

fn is_finder_dark(local_row: i32, local_column: i32) -> bool {
    let finder = 0..FINDER_SIZE;
    let is_inside = finder.contains(&local_row);
    let is_inside_column = finder.contains(&local_column);
    if !is_inside || !is_inside_column {
        return false;
    }
    let last = FINDER_SIZE - 1;
    let is_edge_row = local_row == 0 || local_row == last;
    let is_edge_column = local_column == 0 || local_column == last;
    let core = 2..=4;
    let is_core_row = core.contains(&local_row);
    let is_core_column = core.contains(&local_column);
    let is_edge = is_edge_row || is_edge_column;
    let is_core = is_core_row && is_core_column;
    is_edge || is_core
}

fn qr_path_of(text: &str) -> String {
    let seed = hash_of(text);
    let mut random = RandomStream::of(seed);
    let mut path = String::new();
    for row in 0..QR_MODULES {
        for column in 0..QR_MODULES {
            let origin = finder_origin_of(row, column);
            let roll = random.next();
            let mut is_dark = roll > DARK_THRESHOLD;
            if let Some((origin_row, origin_column)) = origin {
                let local_row = row - origin_row;
                let local_column = column - origin_column;
                is_dark = is_finder_dark(local_row, local_column);
            }
            if !is_dark {
                continue;
            }
            let x = column + QR_QUIET_ZONE;
            let y = row + QR_QUIET_ZONE;
            let segment = format!("M{x} {y}h1v1h-1z");
            path.push_str(&segment);
        }
    }
    path
}

fn view_box() -> String {
    format!("0 0 {QR_VIEWBOX_SIZE} {QR_VIEWBOX_SIZE}")
}

fn expiry_matching(value: &str) -> Option<ExpiryOption> {
    let mut candidates = EXPIRY_OPTIONS.iter();
    let found = candidates.find(|option| option.value == value);
    found.copied()
}

fn expiry_line_of(expiry: &str) -> &'static str {
    let option = expiry_matching(expiry);
    option.map_or("", |option| option.line)
}

fn expiry_label_of(option: &ExpiryOption) -> ItemLabel {
    ItemLabel::new(option.value, option.label)
}

fn expiry_items() -> Vec<ItemLabel> {
    let labels = EXPIRY_OPTIONS.iter().map(expiry_label_of);
    labels.collect()
}

fn approval_line_of(needs_approval: bool) -> String {
    if needs_approval {
        return "They wait in Requests until a manager lets them in".to_string();
    }
    format!("They join the {TEAM_NAME} team as members right away")
}

fn url_of(link: InviteLink) -> String {
    format!("{LINK_BASE}{}", link.token)
}

fn code_text_of(link: InviteLink) -> String {
    link.code.join("-")
}

fn code_key_of(link: InviteLink) -> String {
    link.code.concat()
}

fn next_link_of(previous: usize) -> usize {
    let next = previous + 1;
    next % LINKS.len()
}

fn join_line() -> String {
    format!("Anyone with this link can join the {TEAM_NAME} team")
}

struct QrDrawing {
    key: Key,
    url: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(QrDrawing);

impl QrDrawing {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            url: String::new(),
            presence,
            motion,
        }
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
}

impl RenderOnce for QrDrawing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            url,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let path = qr_path_of(&url);
        paint::vector_in(&view_box())
            .look(cn([
                Look::new()
                    .text_color(theme().foreground)
                    .absolute()
                    .inset_0()
                    .size_full(),
                presence.look(),
            ]))
            .aria_label("Illustrative code of the invite link")
            .shape(
                paint::path(&path).look(Look::new().using(|look, vars| look.fill(vars.current()))),
            )
            .carried(presence)
    }
}

struct QrCode {
    key: Key,
    url: String,
}

component!(QrCode);

impl QrCode {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            url: String::new(),
        }
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
}

impl RenderOnce for QrCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { url, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion(), SwapKind::Label);
        let urls = vec![url];
        let list = use_presence_list(window, cx, &urls, String::clone, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(qr_frame_look())
            .children(rows.into_iter().map(|row| {
                QrDrawing::new(row.presence, variants)
                    .key(row.key.to_string())
                    .url(row.item.clone())
            }))
    }
}

struct InviteLinkContent {
    key: Key,
}

component!(InviteLinkContent);

impl InviteLinkContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InviteLinkContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let link_index = use_signal(window, cx, || 0_usize);
        let expiry = use_signal(window, cx, || FIRST_EXPIRY);
        let needs_approval = use_signal(window, cx, || false);
        let reset_action = use_timed_action(window, cx);
        let link_field_id = use_id(window, cx);
        let approval_id = use_id(window, cx);
        let link = LINKS[link_index()];
        let url = url_of(link);
        let code_text = code_text_of(link);
        let code_key = code_key_of(link);
        let expiry_line = expiry_line_of(expiry());
        let approval_line = approval_line_of(needs_approval());
        let change_expiry = {
            let expiry = expiry.clone();
            move |value: Option<String>| {
                let Some(value) = value else {
                    return;
                };
                let picked = expiry_matching(&value);
                if let Some(picked) = picked {
                    expiry.set(picked.value);
                }
            }
        };
        let commit_reset = move || {
            let next = next_link_of(*link_index.peek());
            link_index.set(next);
        };
        let reset_link = {
            let reset_action = reset_action.clone();
            move |_| reset_action.run(commit_reset)
        };
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_6()
                    .sm(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(13.0)])),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_5())
                    .child(
                        ModalHeader::new()
                            .child(ModalTitle::new().child("Invite with a link"))
                            .child(ModalDescription::new().child(join_line())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .r#for(link_field_id.clone())
                                    .child("Invite link"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        Input::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .min_w_0()
                                                    .flex_1()
                                                    .truncate(),
                                            )
                                            .id(link_field_id)
                                            .readonly(true)
                                            .value(url.clone()),
                                    )
                                    .child(
                                        CopyButton::new()
                                            .text(url.clone())
                                            .label("Copy")
                                            .size(ButtonSize::Default)
                                            .announcement("Invite link copied"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_3(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Link expires after"),
                                    )
                                    .child(
                                        Select::new()
                                            .items(expiry_items())
                                            .value(Some(expiry().to_string()))
                                            .on_value_change(change_expiry)
                                            .child(
                                                SelectTrigger::new()
                                                    .look(Look::new().w_32())
                                                    .child(SelectValue::new()),
                                            )
                                            .child(
                                                SelectContent::new().align(Align::End).children(
                                                    EXPIRY_OPTIONS.into_iter().map(|option| {
                                                        SelectItem::new()
                                                            .key(option.value)
                                                            .value(option.value)
                                                            .child(option.label)
                                                    }),
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                Swap::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .swap_key(expiry_line.to_string())
                                    .kind(SwapKind::Label)
                                    .content(move || expiry_line),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_start().justify_between().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .r#for(approval_id.clone())
                                            .child("Approve people who join"),
                                    )
                                    .child(
                                        Swap::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .min_w_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .swap_key(approval_line.clone())
                                            .kind(SwapKind::Label)
                                            .content_look(
                                                Look::new()
                                                    .max_w_full()
                                                    .min_w_0()
                                                    .whitespace_normal(),
                                            )
                                            .content(move || approval_line.clone()),
                                    ),
                            )
                            .child(
                                Switch::new()
                                    .id(approval_id)
                                    .checked(needs_approval())
                                    .on_checked_change(move |checked: bool| {
                                        needs_approval.set(checked)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                ActionButton::new(reset_action.state(), RESET_LABELS)
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(reset_link)
                                    .idle_icon(|| RefreshCwIcon::new().into_any_element()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("The old link and code stop working"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(scan_panel_look())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Scan to join"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Opens the invite on a phone"),
                            ),
                    )
                    .child(QrCode::new().url(url.clone()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("or enter the code"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                Swap::new()
                                    .look(Look::new().gap_1())
                                    .swap_key(code_key)
                                    .kind(SwapKind::Label)
                                    .content(move || {
                                        Roots::new().children(link.code.into_iter().map(|part| {
                                            div().id(part).look(code_part_look()).child(part)
                                        }))
                                    }),
                            )
                            .child(
                                CopyButton::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .text(code_text)
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Copy the invite code")
                                    .announcement("Invite code copied"),
                            ),
                    ),
            )
    }
}

fn invite_link(_: ()) -> AnyElement {
    InviteLinkContent::new().into_any_element()
}

pub struct Modal03 {
    key: Key,
}

component!(Modal03);
ndekoui_gpui::default_new!(Modal03);

#[allow(dead_code)]
impl Modal03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(invite_link)
            .trigger_label("Open the invite link dialog")
            .size(ModalSize::Xl)
    }
}
