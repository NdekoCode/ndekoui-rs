use std::borrow::Cow;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::RefreshCwIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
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

/// FNV-1a's offset basis and prime.
const HASH_OFFSET: u32 = 2_166_136_261;

const HASH_PRIME: u32 = 16_777_619;

const RANDOM_RANGE: f64 = 4_294_967_296.0;

const DARK_THRESHOLD: f64 = 0.52;

const RESET_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Reset link"),
    working: Cow::Borrowed("Resetting"),
    done: Cow::Borrowed("New link ready"),
};

const QR_FRAME: &str = "bg-card hairline-ring ring-border relative size-40 overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CODE_PART: &str =
    "keycap-3d rounded-md px-2 py-1 font-mono text-[13px] font-medium tabular-nums";

const SCAN_PANEL: &str =
    "bg-foreground/[0.03] flex flex-col items-center gap-4 rounded-xl px-4 py-5 text-center";

/// FNV-1a over the first UTF-16 unit of each character, as the React code
/// hashes.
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

/// A xorshift stream of numbers from 0 to 1, seeded so the same link
/// always draws the same code.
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

/// The corner of the finder pattern a module falls in, if any.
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

/// Draws a code with the look of a QR code, derived from the link so it
/// changes when the link does. It is not a scannable QR encoding: plug a QR
/// encoder in to make it one.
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

#[component]
fn QrDrawing(url: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let path = qr_path_of(&url);
    view! {
        <svg
            viewBox=view_box()
            role="img"
            aria-label="Illustrative code of the invite link"
            shape-rendering="crispEdges"
            class="text-foreground absolute inset-0 size-full"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <path d=path fill="currentColor" />
        </svg>
    }
}

/// The code of the link; a new link crossfades in over the old one.
#[component]
fn QrCode(#[prop(into)] url: Signal<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants =
        Signal::derive(move || swap_variants_of(should_reduce_motion.get(), SwapKind::Label));
    let urls = Signal::derive(move || vec![url.get()]);
    let list = use_presence_list(urls, String::clone, PresenceMode::Sync);
    view! {
        <div class=QR_FRAME>
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <QrDrawing url=row.item presence=row.presence motion=variants />
            </For>
        </div>
    }
}

fn code_part_of(part: &'static str) -> impl IntoView {
    view! { <span class=CODE_PART>{part}</span> }
}

#[component]
fn InviteLinkContent() -> impl IntoView {
    let link_index = RwSignal::new(0_usize);
    let expiry = RwSignal::new(FIRST_EXPIRY);
    let needs_approval = RwSignal::new(false);
    let reset_action = use_timed_action();
    let link_field_id = use_id();
    let link_for = link_field_id.clone();
    let expiry_label_id = use_id();
    let expiry_by = expiry_label_id.clone();
    let approval_id = use_id();
    let approval_for = approval_id.clone();
    let link = Memo::new(move |_| LINKS[link_index.get()]);
    let url = Signal::derive(move || url_of(link.get()));
    let code_text = Signal::derive(move || code_text_of(link.get()));
    let code_key = Signal::derive(move || code_key_of(link.get()));
    let expiry_line = Signal::derive(move || expiry_line_of(expiry.get()).to_string());
    let approval_line = Signal::derive(move || approval_line_of(needs_approval.get()));
    let picked_expiry = Signal::derive(move || {
        let current = expiry.get().to_string();
        Some(Some(current))
    });
    let approval_checked = Signal::derive(move || needs_approval.get());
    let change_expiry = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        let picked = expiry_matching(&value);
        if let Some(picked) = picked {
            expiry.set(picked.value);
        }
    };
    let change_approval = Callback::new(move |checked: bool| needs_approval.set(checked));
    let commit_reset = move || {
        link_index.update(|previous| {
            let next = next_link_of(*previous);
            *previous = next;
        });
    };
    let reset_link = Callback::new(move |_: ev::MouseEvent| reset_action.run(commit_reset));
    let code_parts = move || {
        let parts = link.get().code.into_iter().map(code_part_of);
        parts.collect_view()
    };
    view! {
        <div class="grid gap-6 sm:grid-cols-[minmax(0,1fr)_13rem]">
            <div class="flex min-w-0 flex-col gap-5">
                <ModalHeader>
                    <ModalTitle>"Invite with a link"</ModalTitle>
                    <ModalDescription>{join_line()}</ModalDescription>
                </ModalHeader>
                <div class="flex flex-col gap-1.5">
                    <label for=link_for class="text-[13px] font-medium">
                        "Invite link"
                    </label>
                    <div class="flex items-center gap-2">
                        <Input
                            id=link_field_id
                            attr:readonly=true
                            value=url
                            class="text-muted-foreground min-w-0 flex-1 truncate"
                        />
                        <CopyButton
                            text=url
                            label="Copy"
                            size=ButtonSize::Default
                            announcement="Invite link copied"
                        />
                    </div>
                </div>
                <div class="flex flex-col gap-1.5">
                    <div class="flex items-center justify-between gap-3">
                        <span id=expiry_label_id class="text-[13px] font-medium">
                            "Link expires after"
                        </span>
                        <Select items=expiry_items() value=picked_expiry on_value_change=change_expiry>
                            <SelectTrigger attr:aria-labelledby=expiry_by class="w-32">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent align=Align::End>
                                <For each=move || EXPIRY_OPTIONS key=|option| option.value let:option>
                                    <SelectItem value=option.value>{option.label}</SelectItem>
                                </For>
                            </SelectContent>
                        </Select>
                    </div>
                    <Swap swap_key=expiry_line kind=SwapKind::Label class="text-muted-foreground flex text-xs">
                        {move || expiry_line.get()}
                    </Swap>
                </div>
                <div class="flex items-start justify-between gap-3">
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <label for=approval_for class="text-[13px] font-medium">
                            "Approve people who join"
                        </label>
                        <Swap
                            swap_key=approval_line
                            kind=SwapKind::Label
                            class="text-muted-foreground flex min-w-0 text-xs"
                            content_class="max-w-full min-w-0 whitespace-normal"
                        >
                            {move || approval_line.get()}
                        </Swap>
                    </div>
                    <Switch id=approval_id checked=approval_checked on_checked_change=change_approval />
                </div>
                <div class="flex items-center gap-2">
                    <ActionButton
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        state=reset_action.state()
                        on_click=reset_link
                        idle_icon=|| view! { <RefreshCwIcon /> }
                        labels=RESET_LABELS
                    />
                    <p class="text-muted-foreground text-xs">"The old link and code stop working"</p>
                </div>
            </div>
            <div class=SCAN_PANEL>
                <div class="flex flex-col gap-0.5">
                    <p class="text-[13px] font-medium">"Scan to join"</p>
                    <p class="text-muted-foreground text-xs">"Opens the invite on a phone"</p>
                </div>
                <QrCode url=url />
                <p class="text-muted-foreground text-xs">"or enter the code"</p>
                <div class="flex items-center gap-1.5">
                    <Swap swap_key=code_key kind=SwapKind::Label class="gap-1">
                        {code_parts}
                    </Swap>
                    <CopyButton
                        text=code_text
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        aria_label="Copy the invite code"
                        announcement="Invite code copied"
                        class="text-muted-foreground"
                    />
                </div>
            </div>
        </div>
    }
}

/// An invite link with its expiry and approval, a code to scan beside it,
/// and a reset that makes a new link and code.
#[component]
pub fn Modal03() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open the invite link dialog" size=ModalSize::Xl>
            <InviteLinkContent />
        </ModalPreview>
    }
}
