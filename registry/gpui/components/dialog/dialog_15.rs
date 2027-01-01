use gpui::{FocusHandle, Role};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
    InitialFocusTarget, InteractionType,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

#[derive(Clone, PartialEq)]
struct InviteRow {
    id: u32,
    email: String,
}

const INVITE_LINK: &str = "https://acme.example/join/k7p2m9";

const COPIED_RESET_MS: u64 = 1500;

const SENDING_DURATION_MS: u64 = 1000;

fn icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn copy_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_0p5()
        .my_auto()
        .when_data("disabled", |look| look.opacity(1.0))
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ROW_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: ROW_TRANSITION,
    delay: 0.0,
    exit_transition: ROW_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ROW_TRANSITION,
    delay: 0.0,
    exit_transition: ROW_TRANSITION,
    exit_delay: 0.0,
};

const GLYPH_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const GLYPH_VARIANTS: PresenceMotion = PresenceMotion {
    initial: GLYPH_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: GLYPH_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const GLYPH_FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn initial_rows() -> Vec<InviteRow> {
    vec![
        InviteRow {
            id: 1,
            email: "kofi@fernhill.studio".to_string(),
        },
        InviteRow {
            id: 2,
            email: "lena@fernhill.studio".to_string(),
        },
        InviteRow {
            id: 3,
            email: String::new(),
        },
    ]
}

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE_VARIANTS;
    }
    ROW_VARIANTS
}

fn glyph_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return GLYPH_FADE_VARIANTS;
    }
    GLYPH_VARIANTS
}

fn sent_label_of(count: usize) -> String {
    if count == 1 {
        return "1 invite sent".to_string();
    }
    format!("{count} invites sent")
}

fn submit_view_of(state: SubmitState, filled_count: usize) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Sending invites…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: sent_label_of(filled_count),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Send invites".to_string(),
        },
    }
}

fn is_filled(row: &InviteRow) -> bool {
    let email = row.email.trim();
    !email.is_empty()
}

fn filled_count_of(rows: &[InviteRow]) -> usize {
    let filled = rows.iter().filter(|row| is_filled(row));
    filled.count()
}

fn copy_glyph_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "copied";
    }
    "copy"
}

fn copy_glyph_icon(key: &str) -> AnyElement {
    match key {
        "copied" => CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground))
            .into_any_element(),
        _ => CopyIcon::new().into_any_element(),
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy invite link"
}

fn copy_control_look() -> Look {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn([look, copy_button_look()])
}

fn next_row_id_of(rows: &[InviteRow]) -> u32 {
    let ids = rows.iter().map(|row| row.id);
    let highest_id = ids.max().unwrap_or(0);
    highest_id + 1
}

fn set_email(rows: &mut [InviteRow], row_id: u32, email: String) {
    let row = rows.iter_mut().find(|row| row.id == row_id);
    let Some(row) = row else {
        return;
    };
    row.email = email;
}

fn last_row_id_of(index: usize, row_count: usize, last_input_id: &str) -> Option<String> {
    let is_last_row = index + 1 == row_count;
    if !is_last_row {
        return None;
    }
    Some(last_input_id.to_string())
}

pub struct Dialog15 {
    key: Key,
}

component!(Dialog15);
ndekoui_gpui::default_new!(Dialog15);

#[allow(dead_code)]
impl Dialog15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let link_id = format!("{id}-link");
        let last_input_id = format!("{id}-last-email");
        let rows = use_signal(window, cx, initial_rows);
        let is_copied = use_signal(window, cx, || false);
        let submit_state = use_signal(window, cx, || SubmitState::Idle);
        let added_row_count = use_signal(window, cx, || 0_usize);
        let filled_count = rows.with(|current| filled_count_of(current));
        let submit_view = submit_view_of(submit_state(), filled_count);
        let is_locked = submit_state() != SubmitState::Idle;
        let has_no_email = filled_count == 0;
        let is_submit_blocked = is_locked || has_no_email;
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let trigger_look = trigger_look;
        let copy_look = copy_control_look();
        let copy_label = copy_label_of(is_copied());
        let focus_id = last_input_id.clone();
        let focus_last_input = use_callback(window, cx, move |_: Option<InteractionType>| {
            let target_id = focus_id.clone();
            InitialFocusTarget::Element(target_id)
        });
        let reset_on_open = {
            let submit_state = submit_state.clone();
            move |open: bool| {
                if open {
                    submit_state.set(SubmitState::Idle);
                }
            }
        };
        let send_invites = {
            let is_submit_blocked = is_submit_blocked.clone();
            let submit_state = submit_state.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_submit_blocked {
                    return;
                }
                submit_state.set(SubmitState::Sending);
            }
        };
        let add_row = {
            let added_row_count = added_row_count.clone();
            let rows = rows.clone();
            move |_| {
                rows.with_mut(|current| {
                    let next_id = next_row_id_of(current);
                    let new_row = InviteRow {
                        id: next_id,
                        email: String::new(),
                    };
                    current.push(new_row);
                });
                added_row_count.with_mut(|count| *count += 1);
            }
        };
        let copy_link = {
            let is_copied = is_copied.clone();
            move |_| {
                spawn({
                    let is_copied = is_copied.clone();
                    async move {
                        let has_written = write_text(INVITE_LINK.to_string()).await;
                        if !has_written {
                            is_copied.set(false);
                            return;
                        }
                        is_copied.set(true);
                    }
                });
            }
        };
        use_cleanup_effect(window, cx, move || {
            if submit_state() != SubmitState::Sending {
                return;
            }
            let timeout = start_timeout(
                {
                    let submit_state = submit_state.clone();
                    move || submit_state.set(SubmitState::Sent)
                },
                SENDING_DURATION_MS,
            );
            on_cleanup(move || timeout.clear());
        });
        use_cleanup_effect(window, cx, {
            let is_copied = is_copied.clone();
            move || {
                if !is_copied() {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let is_copied = is_copied.clone();
                        move || is_copied.set(false)
                    },
                    COPIED_RESET_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        Dialog::new()
            .on_open_change(reset_on_open)
            .child(DialogTrigger::new().look(trigger_look).child("Invite teammates"))
            .child(
                DialogContent::new()
                    .initial_focus(
                        Callback::new(move |event| focus_last_input.call(event)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                div()
                                    .look(icon_tile_look())
                                    .data("aria-hidden", true)
                                    .child(UserRoundPlusIcon::new().look(Look::new().size_5())),
                            )
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child("Invite teammates"))
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "People you invite join Fernhill Studio and see every project shared with the team.",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        control::form(
                            send_invites,
                            div()
                                .look(Look::new().flex().flex_col().gap_5())
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_2())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().foreground)
                                                        .text_size(px(13.0))
                                                        .line_height(relative(1.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Invite by email"),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().my_neg_1().flex().flex_col())
                                                .role(Role::Group)
                                                .children(
                                                    InviteList::new(rows)
                                                        .is_locked(is_locked)
                                                        .added_row_count(added_row_count())
                                                        .last_input_id(last_input_id)
                                                        .roots(window, cx),
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .look(Look::new().ml_neg_2p5().w_fit())
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .disabled(is_locked)
                                                .on_click(add_row)
                                                .child(PlusIcon::new().look(Look::new().opacity(0.6)))
                                                .child("Add another"),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .w_full()
                                                .when_data("disabled", |look| look.opacity(1.0)),
                                        )
                                        .r#type("submit")
                                        .size(ButtonSize::Lg)
                                        .disabled(is_submit_blocked)
                                        .focusable_when_disabled(true)
                                        .children(SubmitContent::new(submit_view).roots(window, cx)),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_2().grid().gap_2())
                            .child(
                                Label::new()
                                    .r#for(link_id.clone())
                                    .child("Invite with a link"),
                            )
                            .child(
                                div()
                                    .look(Look::new().relative())
                                    .child(
                                        Input::new()
                                            .look(Look::new().pr_9())
                                            .id(link_id)
                                            .readonly(true)
                                            .default_value(INVITE_LINK),
                                    )
                                    .child(
                                        Tooltip::new()
                                            .child(
                                                TooltipTrigger::new()
                                                    .look(copy_look)
                                                    .delay(0u32)
                                                    .on_click(copy_link)
                                                    .button_disabled(is_copied())
                                                    .focusable_when_disabled(true)
                                                    .aria_label(copy_label)
                                                    .children(
                                                        CopyGlyph::new().is_copied(is_copied()).roots(window, cx),
                                                    ),
                                            )
                                            .child(TooltipContent::new().child("Copy invite link")),
                                    ),
                            ),
                    ),
            )
    }
}

struct InviteList {
    key: Key,
    rows: Signal<Vec<InviteRow>>,
    is_locked: bool,
    added_row_count: usize,
    last_input_id: String,
}

roots!(InviteList);

impl InviteList {
    #[track_caller]
    pub fn new(rows: Signal<Vec<InviteRow>>) -> Self {
        Self {
            key: Key::here(),
            rows,
            is_locked: false,
            added_row_count: 0,
            last_input_id: String::new(),
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn added_row_count(mut self, added_row_count: usize) -> Self {
        self.added_row_count = added_row_count;
        self
    }

    pub fn last_input_id(mut self, last_input_id: impl Into<String>) -> Self {
        self.last_input_id = last_input_id.into();
        self
    }
}

impl RenderRoots for InviteList {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            rows,
            is_locked,
            added_row_count,
            last_input_id,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_variants_of(should_reduce_motion());
        let current_rows = rows();
        let row_count = current_rows.len();
        let list = use_presence_list(
            window,
            cx,
            &current_rows,
            |row: &InviteRow| row.id,
            PresenceMode::Sync,
        );
        let drawn_rows = list.rows();
        Roots::new().children(drawn_rows.into_iter().enumerate().map(|(index, row)| {
            InviteInput::new(row.item, row.presence, row_motion, rows)
                .key(row.key.to_string())
                .index(index)
                .when_some(
                    last_row_id_of(index, row_count, &last_input_id),
                    |parent, input_id| parent.input_id(input_id),
                )
                .added_row_count(added_row_count)
                .is_locked(is_locked)
        }))
    }
}

struct InviteInput {
    key: Key,
    row: InviteRow,
    index: usize,
    input_id: Option<String>,
    added_row_count: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_locked: bool,
    rows: Signal<Vec<InviteRow>>,
}

component!(InviteInput);

impl InviteInput {
    #[track_caller]
    pub fn new(
        row: InviteRow,
        presence: PresenceRow,
        motion: PresenceMotion,
        rows: Signal<Vec<InviteRow>>,
    ) -> Self {
        Self {
            key: Key::here(),
            row,
            index: 0,
            input_id: None,
            added_row_count: 0,
            presence,
            motion,
            is_locked: false,
            rows,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn input_id(mut self, input_id: impl Into<String>) -> Self {
        self.input_id = Some(input_id.into());
        self
    }

    pub fn added_row_count(mut self, added_row_count: usize) -> Self {
        self.added_row_count = added_row_count;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }
}

impl RenderOnce for InviteInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            index,
            input_id,
            added_row_count,
            presence,
            motion,
            is_locked,
            rows,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let position = index + 1;
        let label = format!("Email {position}");
        let row_id = row.id;
        let is_last_row = input_id.is_some();
        let has_added_rows = added_row_count > 0;
        let takes_focus = is_last_row && has_added_rows;
        let change_email = move |email: String| {
            rows.with_mut(|current| set_email(current, row_id, email));
        };
        let focus_on_mount = move |event: FocusHandle| {
            if !takes_focus {
                return;
            }
            spawn(async move {
                control::focus(&event);
            });
        };
        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1().py_1(),
                presence.look(),
            ]))
            .child(
                Input::new()
                    .when_some(input_id, |parent, id| parent.id(id))
                    .r#type("email")
                    .aria_label(label)
                    .placeholder("teammate@fernhill.studio")
                    .value(row.email.clone())
                    .readonly(is_locked)
                    .on_value_change(change_email)
                    .on_mounted(focus_on_mount),
            )
            .carried(presence)
    }
}

struct CopyGlyph {
    key: Key,
    is_copied: bool,
}

roots!(CopyGlyph);

impl CopyGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_copied: false,
        }
    }

    pub fn is_copied(mut self, is_copied: bool) -> Self {
        self.is_copied = is_copied;
        self
    }
}

impl RenderRoots for CopyGlyph {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { is_copied, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let glyph_motion = glyph_variants_of(should_reduce_motion());
        let glyph = copy_glyph_of(is_copied);
        let glyphs = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let glyph_rows = glyphs.rows();
        Roots::new().children(glyph_rows.into_iter().map(|row| {
            GlyphRow::new(row.presence, glyph_motion)
                .key(row.key)
                .glyph(row.item)
        }))
    }
}

struct GlyphRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            glyph: "",
            presence,
            motion,
        }
    }

    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(copy_glyph_icon(glyph))
            .carried(presence)
    }
}
