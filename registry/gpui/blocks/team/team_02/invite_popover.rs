use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::Timer;
use ndekoui_gpui::icons::{
    AlertCircleIcon, CheckIcon, ClockIcon, EyeIcon, Icon, InfoIcon, LoaderCircleIcon, SendIcon,
    UserIcon, UserPenIcon, UserRoundPlusIcon, XIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, LayoutSlide, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, use_layout_slide, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::recipes::{ControlSize, control_recipe};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chip::Chip;
use crate::components::ui::popover::{
    Align, InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverContent,
    PopoverDescription, PopoverTitle, PopoverTrigger,
};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::data::{RoleName, role_label_of, role_of, role_value_of};
use super::member_parts::{SwapSlot, icon_swap_of, label_swap_of, restart, stop};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressState {
    New,
    Pending,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AddressEntry {
    email: String,
    state: AddressState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SendState {
    Idle,
    Sending,
    Sent,
}

#[derive(Clone, Copy)]
struct ChipLook {
    color: &'static str,
    icon: Option<Icon>,
    hint: &'static str,
}

struct RoleOption {
    value: RoleName,
    line: &'static str,
    color: &'static str,
    icon: Icon,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SummaryLine {
    text: String,
    is_error: bool,
}

const PUNCTUATION_SEPARATORS: &str = ",;<>\"'()";

const COMMIT_KEYS: [&str; 5] = ["Enter", ",", ";", " ", "Tab"];

const SENDING_MS: u64 = 800;

const SENT_MS: u64 = 900;

const CHIP_GLYPH_STROKE: f64 = 2.25;

const ROLE_OPTIONS: &[RoleOption] = &[
    RoleOption {
        value: RoleName::Member,
        line: "Tracks time and works on tasks",
        color: "var(--info)",
        icon: UserIcon,
    },
    RoleOption {
        value: RoleName::Manager,
        line: "Also invites people and changes the team",
        color: "var(--success)",
        icon: UserPenIcon,
    },
    RoleOption {
        value: RoleName::Viewer,
        line: "Reads tasks and reports without editing them",
        color: "var(--muted-foreground)",
        icon: EyeIcon,
    },
];

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const MOTION_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const LAYOUT_TRANSITION: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const CHIP_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: MOTION_DEFAULT,
    delay: 0.0,
    exit_transition: MOTION_DEFAULT,
    exit_delay: 0.0,
};

fn field_look() -> Look {
    Look::new()
        .flex()
        .min_h_9()
        .cursor_text()
        .items_start()
        .gap_1()
        .p_1()
}

fn field_focus_look() -> Look {
    Look::new().focus_within(|look| {
        look.border_color(theme().foreground.opacity(0.3))
            .ring(px(3.0), theme().ring.opacity(0.25))
    })
}

fn chips_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .max_h(rems(5.5))
        .min_w_0()
        .flex_1()
        .flex_wrap()
        .items_center()
        .gap_1()
        .overflow_y_scroll()
}

fn chip_look() -> Look {
    Look::new()
        .h_6()
        .max_w_full()
        .gap_1()
        .pr_0p5()
        .pl_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn remove_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .opacity(0.7)
        .hover(|look| look.bg(theme().foreground.opacity(0.1)).opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).opacity(1.0))
}

fn input_look() -> Look {
    Look::new()
        .h_7()
        .min_w_32()
        .flex_1()
        .bg(transparent_black())
        .px_1p5()
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn role_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .w_auto()
        .flex_shrink_0()
        .gap_1()
        .border_color(transparent_black())
        .bg(transparent_black())
        .px_2()
        .shadow_none()
        .ring_width(px(0.0))
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
        .dark(|look| look.bg(transparent_black()))
}

fn chip_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    CHIP_PRESENCE
}

fn chip_look_of(state: AddressState) -> ChipLook {
    match state {
        AddressState::New => ChipLook {
            color: "var(--muted-foreground)",
            icon: None,
            hint: "",
        },
        AddressState::Pending => ChipLook {
            color: "var(--warning)",
            icon: Some(ClockIcon),
            hint: "Already invited: resend it from the list",
        },
        AddressState::Invalid => ChipLook {
            color: "var(--destructive)",
            icon: Some(AlertCircleIcon),
            hint: "Not a valid e-mail address",
        },
    }
}

fn is_js_space(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

fn is_separator(character: char) -> bool {
    let is_space = is_js_space(character);
    let is_punctuation = PUNCTUATION_SEPARATORS.contains(character);
    is_space || is_punctuation
}

fn is_email(value: &str) -> bool {
    let has_space = value.chars().any(is_js_space);
    if has_space {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    let has_second_at = domain.contains('@');
    if local.is_empty() || has_second_at {
        return false;
    }
    let dots = domain
        .char_indices()
        .filter(|(_, character)| *character == '.');
    let mut inner_dots = dots.map(|(index, _)| index);
    let last_index = domain.len().saturating_sub(1);
    inner_dots.any(|index| index > 0 && index < last_index)
}

fn normalize_address(value: &str) -> String {
    let trimmed = value.trim_matches(is_js_space);
    trimmed.to_lowercase()
}

fn split_addresses(text: &str) -> Vec<String> {
    let tokens = text.split(is_separator);
    let holds_an_address = text.contains('@');
    let mut addresses: Vec<String> = Vec::new();
    for token in tokens {
        let address = normalize_address(token);
        let is_empty = address.is_empty();
        let is_name_around = holds_an_address && !address.contains('@');
        let is_repeat = addresses.contains(&address);
        if is_empty || is_name_around || is_repeat {
            continue;
        }
        addresses.push(address);
    }
    addresses
}

fn merge_addresses(current: &[String], added: &[String]) -> Vec<String> {
    let mut merged = current.to_vec();
    for address in added {
        if !merged.contains(address) {
            merged.push(address.clone());
        }
    }
    merged
}

fn state_of(email: &str, taken_emails: &[String]) -> AddressState {
    if !is_email(email) {
        return AddressState::Invalid;
    }
    let is_taken = taken_emails.iter().any(|taken| taken == email);
    if is_taken {
        return AddressState::Pending;
    }
    AddressState::New
}

fn entries_of(addresses: &[String], taken_emails: &[String]) -> Vec<AddressEntry> {
    let mut entries = Vec::with_capacity(addresses.len());
    for email in addresses {
        let state = state_of(email, taken_emails);
        let email = email.clone();
        entries.push(AddressEntry { email, state });
    }
    entries
}

fn new_emails_of(entries: &[AddressEntry]) -> Vec<String> {
    let mut emails = Vec::new();
    for entry in entries {
        if entry.state == AddressState::New {
            emails.push(entry.email.clone());
        }
    }
    emails
}

fn last_email_of(entries: &[AddressEntry]) -> Option<String> {
    let last = entries.last()?;
    Some(last.email.clone())
}

fn count_in(entries: &[AddressEntry], state: AddressState) -> usize {
    let matching = entries.iter().filter(|entry| entry.state == state);
    matching.count()
}

fn send_label_of(state: SendState, count: usize) -> String {
    if state == SendState::Sending {
        return "Sending".to_string();
    }
    if state == SendState::Sent {
        return "Sent".to_string();
    }
    if count > 1 {
        return format!("Send {count} invitations");
    }
    "Send invitation".to_string()
}

fn invalid_line_of(count: usize) -> Option<SummaryLine> {
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some(SummaryLine {
            text: "1 address is not valid. Fix or remove it".to_string(),
            is_error: true,
        });
    }
    Some(SummaryLine {
        text: format!("{count} addresses are not valid. Fix or remove them"),
        is_error: true,
    })
}

fn pending_line_of(count: usize) -> Option<SummaryLine> {
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some(SummaryLine {
            text: "1 address already has an invitation and is skipped".to_string(),
            is_error: false,
        });
    }
    Some(SummaryLine {
        text: format!("{count} addresses already have an invitation and are skipped"),
        is_error: false,
    })
}

fn summary_of(entries: &[AddressEntry]) -> Vec<SummaryLine> {
    let invalid_count = count_in(entries, AddressState::Invalid);
    let pending_count = count_in(entries, AddressState::Pending);
    let lines = [
        invalid_line_of(invalid_count),
        pending_line_of(pending_count),
    ];
    let present = lines.into_iter().flatten();
    present.collect()
}

fn has_invalid_of(lines: &[SummaryLine]) -> bool {
    lines.iter().any(|line| line.is_error)
}

fn summary_look_of(is_error: bool) -> Look {
    if is_error {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn send_key_of(state: &SendState) -> &'static str {
    match state {
        SendState::Idle => "idle",
        SendState::Sending => "sending",
        SendState::Sent => "sent",
    }
}

fn send_glyph_of(state: SendState) -> AnyElement {
    match state {
        SendState::Sending => LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        SendState::Sent => CheckIcon::new().into_any_element(),
        SendState::Idle => SendIcon::new().into_any_element(),
    }
}

fn chip_glyph_of(icon: Icon) -> AnyElement {
    icon.draw()
        .stroke_width(CHIP_GLYPH_STROKE as f32)
        .into_any_element()
}

fn role_glyph_of(icon: Icon) -> AnyElement {
    icon.draw().look(Look::new().size_3p5()).into_any_element()
}

fn role_item_label_of(option: &RoleOption) -> ItemLabel {
    let value = role_value_of(option.value);
    let label = role_label_of(option.value);
    ItemLabel::new(value, label)
}

fn role_item_labels() -> Vec<ItemLabel> {
    let labels = ROLE_OPTIONS.iter().map(role_item_label_of);
    labels.collect()
}

fn tile_style_of(option: &RoleOption) -> Look {
    Look::new().var("chip", css_color(option.color))
}

fn layout_of(rows: &[PresenceItem<String, AddressEntry>]) -> String {
    let keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
    keys.join(",")
}

struct SendButton {
    key: Key,
    state: SendState,
    count: usize,
    is_disabled: bool,
}

component!(SendButton);

impl SendButton {
    #[track_caller]
    pub fn new(state: SendState) -> Self {
        Self {
            key: Key::here(),
            state,
            count: 0,
            is_disabled: false,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }
}

impl RenderOnce for SendButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            count,
            is_disabled,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_swap_of(should_reduce_motion());
        let label_variants = label_swap_of(should_reduce_motion());
        let label = send_label_of(state, count);
        let is_sending = state == SendState::Sending;
        let glyphs = use_swap(window, cx, &state, send_key_of);
        let glyph_rows = glyphs.rows();
        let labels = use_swap(window, cx, &label, String::clone);
        let label_rows = labels.rows();
        Button::new()
            .r#type("submit")
            .disabled(is_disabled)
            .aria_busy(is_sending)
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .children(glyph_rows.into_iter().map(|row| {
                        SwapSlot::new(row.presence, icon_variants)
                            .key(row.key)
                            .look(Look::new().flex())
                            .child(send_glyph_of(row.item))
                    })),
            )
            .child(
                AnimatedSize::new()
                    .axis(SizeAxis::Width)
                    .r#as(AnimatedSizeAs::Span)
                    .child(div().look(Look::new().relative().flex()).children(
                        label_rows.into_iter().map(|row| {
                            SwapSlot::new(row.presence, label_variants)
                                .key(row.key.to_string())
                                .look(Look::new().whitespace_nowrap())
                                .child(row.item.to_string())
                        }),
                    )),
            )
    }
}

struct RoleSelect {
    key: Key,
    role: RoleName,
    on_change: EventHandler<RoleName>,
}

component!(RoleSelect);

impl RoleSelect {
    #[track_caller]
    pub fn new(role: RoleName) -> Self {
        Self {
            key: Key::here(),
            role,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(RoleName) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for RoleSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            role, on_change, ..
        } = self;

        let items = role_item_labels();
        let value = role_value_of(role);
        let change_value = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            let Some(picked) = role_of(&next) else {
                return;
            };
            on_change.call(picked);
        };
        Select::new()
            .items(items)
            .value(Some(value.to_string()))
            .on_value_change(change_value)
            .child(
                SelectTrigger::new()
                    .look(role_trigger_look())
                    .size(ControlSize::Sm)
                    .aria_label("Role of the people invited")
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new()
                    .look(Look::new().w_72())
                    .align(Align::End)
                    .children(ROLE_OPTIONS.iter().map(|option| {
                        SelectItem::new()
                            .key(role_value_of(option.value))
                            .look(Look::new().h_auto().py_1p5())
                            .value(role_value_of(option.value))
                            .child(
                                div()
                                    .look(cn([
                                        tile_style_of(option),
                                        Look::new()
                                            .using(|look, vars| {
                                                look.chip_3d(vars.color_or("chip", vars.current()))
                                            })
                                            .flex()
                                            .size_7()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    ]))
                                    .child(role_glyph_of(option.icon)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(role_label_of(option.value)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(relative(1.375)),
                                            )
                                            .child(option.line),
                                    ),
                            )
                    })),
            )
    }
}

#[allow(dead_code)]
struct AddressChip {
    key: Key,
    entry: AddressEntry,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
    on_remove: EventHandler<String>,
}

component!(AddressChip);

#[allow(dead_code)]
impl AddressChip {
    #[track_caller]
    pub fn new(
        entry: AddressEntry,
        presence: PresenceRow,
        motion: PresenceMotion,
        slide: LayoutSlide,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
            slide,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AddressChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let look = chip_look_of(entry.state);
        let has_hint = !look.hint.is_empty();
        let glyph = look.icon.map(chip_glyph_of);
        let remove_label = format!("Remove {}", entry.email);
        let removed = entry.email.clone();
        html::tag()
            .look(cn([Look::new().flex().max_w_full(), presence.look()]))
            .title(look.hint)
            .child(
                Chip::new()
                    .look(chip_look())
                    .color(css_color(look.color))
                    .children(glyph)
                    .child(
                        div()
                            .look(Look::new().truncate())
                            .child(entry.email.clone()),
                    )
                    .when(has_hint, |parent| {
                        parent.child(div().look(Look::new().sr_only()).child(look.hint))
                    })
                    .child(
                        html::button()
                            .look(remove_look())
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(removed.clone()))
                            .child(XIcon::new().look(Look::new().size_3())),
                    ),
            )
            .carried(presence)
    }
}

struct AddressList {
    key: Key,
    entries: Vec<AddressEntry>,
    on_remove: EventHandler<String>,
}

roots!(AddressList);

impl AddressList {
    #[track_caller]
    pub fn new(entries: Vec<AddressEntry>) -> Self {
        Self {
            key: Key::here(),
            entries,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderRoots for AddressList {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            entries, on_remove, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = chip_variants_of(reduce);
        let slide = use_layout_slide(window, cx);
        let list = use_presence_list(
            window,
            cx,
            &entries,
            |entry: &AddressEntry| entry.email.clone(),
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        let layout = layout_of(&rows);
        slide.follow(&layout, &LAYOUT_TRANSITION, reduce);
        Roots::new().children(rows.into_iter().map(|row| {
            AddressChip::new(row.item, row.presence, motion, slide)
                .key(row.key.clone())
                .on_remove({
                    let on_remove = on_remove.clone();
                    move |event| on_remove.call(event)
                })
        }))
    }
}

#[allow(dead_code)]
struct SummaryNote {
    key: Key,
    id: String,
    summary: Vec<SummaryLine>,
}

component!(SummaryNote);

#[allow(dead_code)]
impl SummaryNote {
    #[track_caller]
    pub fn new(summary: Vec<SummaryLine>) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            summary,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for SummaryNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { summary, .. } = self;

        let has_summary = !summary.is_empty();
        AnimatedSize::new().child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .items_center()
                                .gap_1p5(),
                        )
                        .child(InfoIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                        .child("Press Enter or a comma after each address"),
                )
                .when(has_summary, |parent| {
                    parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5().pl_5())
                            .role(Role::List)
                            .children(summary.into_iter().map(|line| {
                                div()
                                    .id(line.text.clone())
                                    .look(summary_look_of(line.is_error))
                                    .child(line.text.clone())
                            })),
                    )
                }),
        )
    }
}

async fn take_pastes(script: Script, on_paste: Callback<String>) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(pasted) = received else {
            return;
        };
        on_paste.call(pasted);
    }
}

pub struct InvitePopover {
    key: Key,
    team_name: &'static str,
    taken_emails: Vec<String>,
    on_invite: EventHandler<(String, RoleName)>,
}

component!(InvitePopover);

#[allow(dead_code)]
impl InvitePopover {
    #[track_caller]
    pub fn new(taken_emails: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            team_name: "",
            taken_emails,
            on_invite: Callback::new(|_| {}),
        }
    }

    pub fn team_name(mut self, team_name: &'static str) -> Self {
        self.team_name = team_name;
        self
    }

    pub fn on_invite(mut self, on_invite: impl Fn((String, RoleName)) + 'static) -> Self {
        self.on_invite = Callback::new(on_invite);
        self
    }
}

impl RenderOnce for InvitePopover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            team_name,
            taken_emails,
            on_invite,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let addresses = use_signal(window, cx, Vec::<String>::new);
        let draft = use_signal(window, cx, String::new);
        let role = use_signal(window, cx, || RoleName::Member);
        let send_state = use_signal(window, cx, || SendState::Idle);
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let paste_script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        let input_id = use_id(window, cx);
        let summary_id = use_id(window, cx);
        let own_field_look = cn([control_recipe(), field_look(), field_focus_look()]);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let entries = entries_of(&addresses(), &taken_emails);
        let typed = split_addresses(&draft());
        let with_draft = merge_addresses(&addresses(), &typed);
        let with_draft_entries = entries_of(&with_draft, &taken_emails);
        let new_emails = new_emails_of(&with_draft_entries);
        let send_count = new_emails.len();
        let is_send_disabled = send_count == 0;
        let summary = summary_of(&entries);
        let has_entries = !entries.is_empty();
        let has_invalid = has_invalid_of(&summary);
        let invalid_mark = has_invalid.then_some("true");
        let last_email = last_email_of(&entries);
        let current_draft = draft();
        let is_draft_blank = current_draft.trim().is_empty();
        let has_no_draft = current_draft.is_empty();
        let focus_input = {
            let input_ref = input_ref.clone();
            move || {
                let Some(element) = input_ref() else {
                    return;
                };
                spawn(async move {
                    control::focus(&element);
                });
            }
        };
        let focus_id = input_id.clone();
        let focus_field = use_callback(window, cx, move |_: Option<InteractionType>| {
            let target_id = focus_id.clone();
            InitialFocusTarget::Element(target_id)
        });
        let change_open = {
            let addresses = addresses.clone();
            let draft = draft.clone();
            let is_open = is_open.clone();
            let send_state = send_state.clone();
            let timer = timer.clone();
            move |(next_open, _): (bool, OpenChangeReason)| {
                if next_open {
                    stop(timer);
                    addresses.set(Vec::new());
                    draft.set(String::new());
                    send_state.set(SendState::Idle);
                }
                is_open.set(next_open);
            }
        };
        let add_from_text = {
            let addresses = addresses.clone();
            move |text: &str| {
                let added = split_addresses(text);
                let merged = merge_addresses(&addresses.peek(), &added);
                addresses.set(merged);
            }
        };
        let commit_draft = {
            let add_from_text = add_from_text.clone();
            let draft = draft.clone();
            move || {
                let typed = draft.peek().clone();
                let typed = typed.trim();
                if typed.is_empty() {
                    return false;
                }
                add_from_text(typed);
                draft.set(String::new());
                true
            }
        };
        let remove_address = {
            let addresses = addresses.clone();
            let focus_input = focus_input.clone();
            move |email: String| {
                addresses.with_mut(|current| current.retain(|item| *item != email));
                focus_input();
            }
        };
        let take_paste = use_callback(window, cx, {
            let draft = draft.clone();
            move |pasted: String| {
                let typed = draft.peek().clone();
                let text = format!("{typed} {pasted}");
                add_from_text(&text);
                draft.set(String::new());
            }
        });
        let paste_field_id = input_id.clone();
        use_effect(window, cx, {
            let paste_script = paste_script.clone();
            move || {
                let script = take_pastes_script();
                let field_id = paste_field_id.clone();
                let _ = script.send(field_id);
                paste_script.set(Some(script));
                spawn(take_pastes(script, take_paste.clone()));
            }
        });
        use_drop(window, cx, move || {
            let script = paste_script.try_peek().map(|script| *script);
            if let Ok(Some(script)) = script {
                let _ = script.send(());
            }
        });
        let change_draft = {
            let draft = draft.clone();
            move |event: FormEvent| {
                let value = event.value();
                draft.set(value);
            }
        };
        let handle_key_down = {
            let commit_draft = commit_draft.clone();
            let remove_address = remove_address.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let is_enter = key == "Enter";
                let sends_from_empty_line = is_enter && is_draft_blank;
                if sends_from_empty_line {
                    return;
                }
                let is_commit_key = COMMIT_KEYS.contains(&key.as_str());
                if is_commit_key {
                    let has_committed = commit_draft();
                    let is_tab = key == "Tab";
                    let keeps_tab_moving = is_tab && !has_committed;
                    if !keeps_tab_moving {
                        prevent_default();
                    }
                    return;
                }
                let is_backspace = key == "Backspace";
                let takes_last_chip = is_backspace && has_no_draft;
                if !takes_last_chip {
                    return;
                }
                let Some(last_email) = last_email.clone() else {
                    return;
                };
                remove_address(last_email);
            }
        };
        let commit_on_blur = move |_| {
            commit_draft();
        };
        let deliver = {
            let addresses = addresses.clone();
            let role = role.clone();
            move |queued: Vec<String>| {
                let picked = *role.peek();
                for email in &queued {
                    on_invite.call((email.clone(), picked));
                }
                addresses.with_mut(|current| current.retain(|email| !queued.contains(email)));
            }
        };
        let send = {
            let is_open = is_open.clone();
            let send_state = send_state.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_idle = *send_state.peek() == SendState::Idle;
                if !is_idle {
                    return;
                }
                let queued = new_emails.clone();
                addresses.set(with_draft.clone());
                draft.set(String::new());
                if queued.is_empty() {
                    return;
                }
                send_state.set(SendState::Sending);
                restart(
                    timer,
                    {
                        let deliver = deliver.clone();
                        let is_open = is_open.clone();
                        let send_state = send_state.clone();
                        let timer = timer.clone();
                        move || {
                            deliver(queued);
                            send_state.set(SendState::Sent);
                            restart(
                                timer,
                                {
                                    let is_open = is_open.clone();
                                    move || is_open.set(false)
                                },
                                SENT_MS,
                            );
                        }
                    },
                    SENDING_MS,
                );
            }
        };
        Popover::new()
            .open(is_open())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .child(UserRoundPlusIcon::new())
                    .child("Invite"),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w(px(384.0).min(vw(100.0) + px(-32.0))))
                    .align(Align::End)
                    .initial_focus(Callback::new(move |event| focus_field.call(event)))
                    .child(
                        control::form(
                            send,
                            div()
                                .look(Look::new().flex().flex_col().gap_3())
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1())
                                        .child(
                                            PopoverTitle::new().child(format!("Invite to {team_name}")),
                                        )
                                        .child(
                                            PopoverDescription::new()
                                                .child("They get an e-mail with a link to join the team"),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1p5())
                                        .child(
                                            html::tag()
                                                .look(own_field_look)
                                                .on_click(move |_| focus_input())
                                                .data("invalid", invalid_mark.is_some())
                                                .child(
                                                    div()
                                                        .look(chips_look())
                                                        .when(
                                                            has_entries,
                                                            |parent| {
                                                                parent
                                                                    .children(
                                                                        AddressList::new(entries)
                                                                            .on_remove(move |email: String| remove_address(email))
                                                                            .roots(window, cx),
                                                                    )
                                                            },
                                                        )
                                                        .child(
                                                            html::label()
                                                                .look(Look::new().sr_only())
                                                                .r#for(input_id.clone())
                                                                .child("E-mail addresses"),
                                                        )
                                                        .child(
                                                            html::input()
                                                                .look(input_look())
                                                                .on_mounted(move |event| input_ref.set(Some(event)))
                                                                .id(input_id.clone())
                                                                .r#type("text")
                                                                .value(current_draft)
                                                                .aria_invalid(invalid_mark.is_some())
                                                                .placeholder("name@company.com, another@company.com")
                                                                .on_input(change_draft)
                                                                .on_key_down(handle_key_down)
                                                                .on_blur(commit_on_blur),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().flex().h_7().flex_shrink_0().items_center(),
                                                        )
                                                        .child(
                                                            RoleSelect::new(role())
                                                                .on_change(move |picked: RoleName| role.set(picked)),
                                                        ),
                                                ),
                                        )
                                        .child(SummaryNote::new(summary).id(summary_id.clone())),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().justify_end())
                                        .child(
                                            SendButton::new(send_state())
                                                .count(send_count)
                                                .is_disabled(is_send_disabled),
                                        ),
                                ),
                        ),
                    ),
            )
    }
}

pub(super) fn take_pastes_script() -> Script {
    Script::run(|item| async move {
        let Ok(field_id) = item.recv::<String>().await else {
            return;
        };
        let _pastes = page::pastes_in(&field_id, move |pasted| {
            let _ = item.send(pasted);
        });
        let _ = item.recv::<()>().await;
    })
}
