use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArchiveIcon, ArrowLeftIcon, ArrowRightIcon, ArrowUpRightIcon, CheckIcon, InboxIcon, MailIcon,
    SendIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::Reply;
use super::data::{InboxItem, NotificationKind, Person, StatusId, YOU};
use super::glyphs::{IssueTypeGem, PersonAvatar, SenderAvatar, StatusChip};
use super::motion_parts::{Swap, row_collapse_of};

const PANE_FADE_TRANSITION: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const PANE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const PANE_FADE: PresenceMotion = PresenceMotion {
    initial: PANE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: PANE_HIDDEN,
    transition: PANE_FADE_TRANSITION,
    delay: 0.0,
    exit_transition: PANE_FADE_TRANSITION,
    exit_delay: 0.0,
};

fn event_of(kind: NotificationKind) -> &'static str {
    match kind {
        NotificationKind::Mention { .. } => "mentioned you",
        NotificationKind::Comment { .. } => "commented",
        NotificationKind::Assigned { .. } => "assigned this task to you",
        NotificationKind::Status { .. } => "changed the status",
    }
}

fn read_label_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "Mark as read";
    }
    "Mark as unread"
}

fn first_name_of(name: &'static str) -> &'static str {
    let Some((first_name, _)) = name.split_once(' ') else {
        return name;
    };
    first_name
}

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let modifiers = event.keystroke.modifiers;
    let has_modifier = modifiers.platform || modifiers.control;
    is_enter && has_modifier
}

fn replies_of(replies: &[Reply], item_id: &str) -> Vec<Reply> {
    let of_item = replies.iter().filter(|reply| reply.item_id == item_id);
    of_item.cloned().collect()
}

fn key_of_reply(reply: &Reply) -> usize {
    reply.number
}

fn key_of_item(item: &InboxItem) -> &'static str {
    item.id
}

struct ReplyRow {
    key: Key,
    reply: Reply,
    presence: PresenceRow,
}

component!(ReplyRow);

impl ReplyRow {
    #[track_caller]
    pub fn new(reply: Reply, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            reply,
            presence,
        }
    }
}

impl RenderOnce for ReplyRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            reply, presence, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_collapse_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3().pb_4())
                    .child(PersonAvatar::new(YOU))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                html::inline()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child(YOU.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(" · now"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mt_0p5()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .whitespace_normal(),
                                    )
                                    .child(reply.text.clone()),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct ReplyThread {
    key: Key,
    item_id: &'static str,
    quote: &'static str,
    sender_name: &'static str,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
}

component!(ReplyThread);

impl ReplyThread {
    #[track_caller]
    pub fn new(replies: Vec<Reply>) -> Self {
        Self {
            key: Key::here(),
            item_id: "",
            quote: "",
            sender_name: "",
            replies,
            on_reply: Callback::new(|_| {}),
        }
    }

    pub fn item_id(mut self, item_id: &'static str) -> Self {
        self.item_id = item_id;
        self
    }

    pub fn quote(mut self, quote: &'static str) -> Self {
        self.quote = quote;
        self
    }

    pub fn sender_name(mut self, sender_name: &'static str) -> Self {
        self.sender_name = sender_name;
        self
    }

    pub fn on_reply(mut self, on_reply: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_reply = Callback::new(on_reply);
        self
    }
}

impl RenderOnce for ReplyThread {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item_id,
            quote,
            sender_name,
            replies,
            on_reply,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let draft = use_signal(window, cx, String::new);
        let trimmed = draft.read().trim().to_string();
        let can_send = !trimmed.is_empty();
        let placeholder = format!("Reply to {}", first_name_of(sender_name));
        let thread = replies_of(&replies, item_id);
        let list = use_presence_list(window, cx, &thread, key_of_reply, PresenceMode::Sync);
        let rows = list.rows();
        let submit = {
            let draft = draft.clone();
            move || {
                let trimmed = draft.peek().trim().to_string();
                if trimmed.is_empty() {
                    return;
                }
                on_reply.call((item_id, trimmed));
                draft.set(String::new());
            }
        };
        let handle_submit = {
            let submit = submit.clone();
            move |_: FormEvent| {
                prevent_default();
                submit();
            }
        };
        let send_on_shortcut = move |event: KeyDownEvent| {
            if !is_send_key(&event) {
                return;
            }
            prevent_default();
            submit();
        };
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.025))
                            .ring(theme().hairline, theme().border)
                            .rounded(theme().radius_xl)
                            .px_4()
                            .py_3()
                            .text_size(px(13.0))
                            .line_height(rems(1.5)),
                    )
                    .child(quote),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Your replies")
                    .children(
                        rows.into_iter()
                            .map(|row| ReplyRow::new(row.item, row.presence).key(row.key)),
                    ),
            )
            .child(control::form(
                handle_submit,
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        html::label()
                            .look(Look::new().sr_only())
                            .r#for(field_id.clone())
                            .child(placeholder.clone()),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h_16())
                            .id(field_id)
                            .value(draft())
                            .on_value_change(move |text: String| draft.set(text))
                            .on_key_down(send_on_shortcut)
                            .placeholder(placeholder)
                            .rows(2),
                    )
                    .child(
                        div().look(Look::new().flex().justify_end()).child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .disabled(!can_send)
                                .child(SendIcon::new())
                                .child("Reply"),
                        ),
                    ),
            ))
    }
}

struct AssignmentFacts {
    key: Key,
    due: &'static str,
    estimate: &'static str,
    status: StatusId,
    sender: Person,
}

component!(AssignmentFacts);

impl AssignmentFacts {
    #[track_caller]
    pub fn new(status: StatusId, sender: Person) -> Self {
        Self {
            key: Key::here(),
            due: "",
            estimate: "",
            status,
            sender,
        }
    }

    pub fn due(mut self, due: &'static str) -> Self {
        self.due = due;
        self
    }

    pub fn estimate(mut self, estimate: &'static str) -> Self {
        self.estimate = estimate;
        self
    }
}

impl RenderOnce for AssignmentFacts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            due,
            estimate,
            status,
            sender,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Rem(7.0), Track::Fr(1.0)])
                    .gap_y_3()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Status"),
            )
            .child(div().child(StatusChip::new(status)))
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Due"),
            )
            .child(div().child(due))
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Estimate"),
            )
            .child(div().look(Look::new().tabular()).child(estimate))
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Assigned by"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(PersonAvatar::new(sender).look(Look::new().size_5().text_size(px(9.0))))
                    .child(sender.name),
            )
    }
}

struct StatusChange {
    key: Key,
    from: StatusId,
    to: StatusId,
}

component!(StatusChange);

impl StatusChange {
    #[track_caller]
    pub fn new(from: StatusId, to: StatusId) -> Self {
        Self {
            key: Key::here(),
            from,
            to,
        }
    }
}

impl RenderOnce for StatusChange {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { from, to, .. } = self;

        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(StatusChip::new(from))
            .child(
                ArrowRightIcon::new()
                    .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
            )
            .child(div().look(Look::new().sr_only()).child("to"))
            .child(StatusChip::new(to))
    }
}

fn kind_view_of(
    item: InboxItem,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
) -> AnyElement {
    match item.kind {
        NotificationKind::Mention { quote } | NotificationKind::Comment { quote } => {
            ReplyThread::new(replies)
                .item_id(item.id)
                .quote(quote)
                .sender_name(item.sender.name)
                .on_reply(move |event| on_reply.call(event))
                .into_any_element()
        }
        NotificationKind::Assigned {
            due,
            estimate,
            status,
        } => AssignmentFacts::new(status, item.sender)
            .due(due)
            .estimate(estimate)
            .into_any_element(),
        NotificationKind::Status { from, to } => StatusChange::new(from, to).into_any_element(),
    }
}

struct DetailBody {
    key: Key,
    item: InboxItem,
    presence: PresenceRow,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
}

component!(DetailBody);

impl DetailBody {
    #[track_caller]
    pub fn new(item: InboxItem, presence: PresenceRow, replies: Vec<Reply>) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            replies,
            on_reply: Callback::new(|_| {}),
        }
    }

    pub fn on_reply(mut self, on_reply: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_reply = Callback::new(on_reply);
        self
    }
}

impl RenderOnce for DetailBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            replies,
            on_reply,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, PANE_FADE);
        let event = event_of(item.kind);
        let kind_view = kind_view_of(item, replies, on_reply);
        div()
            .look(cn([
                Look::new()
                    .mx_auto()
                    .w_full()
                    .max_w(rems(36.0))
                    .px_4()
                    .pt_2()
                    .pb_8()
                    .md(|look| look.px_8()),
                presence.look(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_5())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child(item.task.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("{} · {}", item.task.project, item.task.key)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3())
                            .child(SenderAvatar::new(item.sender, item.kind))
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(item.sender.name),
                                    )
                                    .child(format!(" {event}"))
                                    .child(
                                        div()
                                            .look(Look::new().tabular())
                                            .child(format!(" · {}", item.time)),
                                    ),
                            ),
                    )
                    .child(kind_view),
            )
            .carried(presence)
    }
}

struct DetailBodies {
    key: Key,
    item: InboxItem,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
}

component!(DetailBodies);

impl DetailBodies {
    #[track_caller]
    pub fn new(item: InboxItem, replies: Vec<Reply>) -> Self {
        Self {
            key: Key::here(),
            item,
            replies,
            on_reply: Callback::new(|_| {}),
        }
    }

    pub fn on_reply(mut self, on_reply: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_reply = Callback::new(on_reply);
        self
    }
}

impl RenderOnce for DetailBodies {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            replies,
            on_reply,
            ..
        } = self;

        let list = use_swap(window, cx, &item, key_of_item);
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .relative()
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll(),
            )
            .children(rows.into_iter().map(|row| {
                DetailBody::new(row.item, row.presence, replies.clone())
                    .key(row.key)
                    .on_reply({
                        let on_reply = on_reply.clone();
                        move |event| on_reply.call(event)
                    })
            }))
    }
}

struct NothingSelected {
    key: Key,
}

component!(NothingSelected);

impl NothingSelected {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NothingSelected {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(InboxIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_3()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Nothing selected"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .max_w(rems(15.0))
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child("Pick a notification to read it here, or press the arrows in the list"),
            )
    }
}

pub struct NotificationDetail {
    key: Key,
    item: Option<InboxItem>,
    replies: Vec<Reply>,
    on_back: EventHandler<()>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
    on_reply: EventHandler<(&'static str, String)>,
}

component!(NotificationDetail);

#[allow(dead_code)]
impl NotificationDetail {
    #[track_caller]
    pub fn new(replies: Vec<Reply>) -> Self {
        Self {
            key: Key::here(),
            item: None,
            replies,
            on_back: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
            on_reply: Callback::new(|_| {}),
        }
    }

    pub fn item(mut self, item: InboxItem) -> Self {
        self.item = Some(item);
        self
    }

    pub fn on_back(mut self, on_back: impl Fn(()) + 'static) -> Self {
        self.on_back = Callback::new(on_back);
        self
    }

    pub fn on_toggle_read(mut self, on_toggle_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_read = Callback::new(on_toggle_read);
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(&'static str) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }

    pub fn on_reply(mut self, on_reply: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_reply = Callback::new(on_reply);
        self
    }
}

impl RenderOnce for NotificationDetail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            replies,
            on_back,
            on_toggle_read,
            on_archive,
            on_reply,
            ..
        } = self;

        let Some(item) = item else {
            return NothingSelected::new().into_any_element();
        };
        let item_id = item.id;
        let read_label = read_label_of(item.is_unread);
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let action_look = cn([look, Look::new().text_color(theme().muted_foreground)]);
        let read_look = action_look.clone();
        div()
            .look(Look::new().flex().h_full().min_h_0().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_12()
                            .flex_shrink_0()
                            .items_center()
                            .gap_1()
                            .px_3()
                            .md(|look| look.px_5()),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_neg_1()
                                    .md(|look| look.hidden()),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Back to the inbox")
                            .on_click(move |_| on_back.call(()))
                            .child(ArrowLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(IssueTypeGem::new(item.task.issue_type))
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(item.task.key),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(
                                Tooltip::new()
                                    .child(
                                        TooltipTrigger::new()
                                            .look(read_look)
                                            .on_click({
                                                let item_id = item_id;
                                                move |_| on_toggle_read.call(item_id)
                                            })
                                            .aria_label(read_label)
                                            .children(
                                                Swap::new()
                                                    .swap_key(item.is_unread.to_string())
                                                    .content({
                                                        let item = item.clone();
                                                        move || {
                                                            Roots::new()
                                                                .when(item.is_unread, |parent| {
                                                                    parent.child(CheckIcon::new())
                                                                })
                                                                .when(!item.is_unread, |parent| {
                                                                    parent.child(MailIcon::new())
                                                                })
                                                        }
                                                    })
                                                    .roots(window, cx),
                                            ),
                                    )
                                    .child(TooltipContent::new().child(read_label)),
                            )
                            .child(
                                Tooltip::new()
                                    .child(
                                        TooltipTrigger::new()
                                            .look(action_look)
                                            .on_click(move |_| on_archive.call(item_id))
                                            .aria_label("Archive")
                                            .child(ArchiveIcon::new()),
                                    )
                                    .child(TooltipContent::new().child("Archive")),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().ml_1())
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .href("#")
                                    .child("Open task")
                                    .child(ArrowUpRightIcon::new()),
                            ),
                    ),
            )
            .child(DetailBodies::new(item, replies).on_reply(move |event| on_reply.call(event)))
            .into_any_element()
    }
}
