use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArchiveIcon, CheckIcon, MailIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipStore,
    TooltipTrigger, use_tooltip_handle,
};

use super::data::{InboxItem, PEOPLE, Person, TEAM_KEY};
use super::inbox_glyphs::{IssueTypeGem, SenderAvatar};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ENTER_OPACITY: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT_OPACITY: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const FADE_ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ENTER_OPACITY),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(EXIT_OPACITY),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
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
    transition: FADE_ENTER,
    delay: 0.0,
    exit_transition: FADE_EXIT,
    exit_delay: 0.0,
};

fn action_button_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn title_look() -> Look {
    Look::new()
        .truncate()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

#[derive(Clone, Copy, PartialEq)]
enum RowAction {
    ReadToggle,
    Archive,
}

fn row_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

fn sender_of(item: &InboxItem) -> Person {
    let found = PEOPLE.iter().find(|person| person.id == item.sender_id);
    let Some(found) = found else {
        return PEOPLE[0];
    };
    *found
}

fn read_toggle_label_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "Mark as read";
    }
    "Mark as unread"
}

fn hint_label_of(action: RowAction, is_unread: bool) -> &'static str {
    if action == RowAction::Archive {
        return "Archive";
    }
    read_toggle_label_of(is_unread)
}

fn first_name_of(name: &str) -> &str {
    let mut words = name.split(' ');
    let first = words.next();
    first.unwrap_or_default()
}

fn event_line_of(sender_name: &str, item: &InboxItem) -> String {
    let first_name = first_name_of(sender_name);
    let Some(excerpt) = item.excerpt else {
        return format!("{first_name} {}", item.event);
    };
    format!("{first_name} {}: {excerpt}", item.event)
}

fn title_tone_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new();
    }
    Look::new().text_color(theme().muted_foreground)
}

pub struct InboxRow {
    key: Key,
    item: InboxItem,
    presence: PresenceRow,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(InboxRow);

#[allow(dead_code)]
impl InboxRow {
    #[track_caller]
    pub fn new(item: InboxItem, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            on_open: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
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
}

impl RenderOnce for InboxRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            on_open,
            on_toggle_read,
            on_archive,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let item_id = item.id;
        let is_unread = item.is_unread;
        let sender = sender_of(&item);
        let key = format!("{TEAM_KEY}-{}", item.task_number);
        let event_line = event_line_of(sender.name, &item);
        let read_label = read_toggle_label_of(is_unread);
        let title_tone = title_tone_of(is_unread);
        let own_title_look = cn([title_look(), title_tone]);
        let action_hint = use_tooltip_handle::<RowAction>(window, cx);
        let action = action_hint.payload();
        let hint = action.map(|action| hint_label_of(action, is_unread));
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .group("row")
                            .relative()
                            .flex()
                            .items_start()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .px_2p5()
                            .py_2p5()
                            .focus_within(|look| look.bg(theme().foreground.opacity(0.03)))
                            .hover(|look| look.bg(theme().foreground.opacity(0.03))),
                    )
                    .when(is_unread, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().primary)
                                        .absolute()
                                        .left_1()
                                        .top(rems(1.15))
                                        .size_1p5()
                                        .rounded_full(),
                                )
                                .data("aria-hidden", true),
                        )
                    })
                    .child(SenderAvatar::new(sender, item.kind))
                    .child(
                        html::button()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .flex_1()
                                    .cursor_pointer()
                                    .text_left()
                                    .after(|look| {
                                        look.absolute().inset_0().rounded(theme().radius_lg)
                                    })
                                    .focus_visible(|look| {
                                        look.after(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        })
                                    }),
                            )
                            .on_click({
                                let item_id = item_id;
                                move |_| on_open.call(item_id)
                            })
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                                    .child(IssueTypeGem::new(item.task_type))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(key),
                                    )
                                    .child(div().look(own_title_look).child(item.task_title)),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_0p5()
                                            .line_clamp(1)
                                            .block()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().hidden())
                                            .data("aria-hidden", true)
                                            .child(format!("{} · ", item.age)),
                                    )
                                    .child(event_line),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!(", {}", item.age))
                                    .when(is_unread, |parent| parent.child(", unread")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .z(10)
                                    .flex()
                                    .h_5()
                                    .flex_shrink_0()
                                    .items_center(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular()
                                            .transition(Moves::OPACITY, 150, Curve::Default)
                                            .group_focus_within("row", |look| look.opacity(0.0))
                                            .group_hover("row", |look| look.opacity(0.0)),
                                    )
                                    .data("aria-hidden", true)
                                    .child(item.age),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .absolute()
                                            .right_0()
                                            .flex()
                                            .items_center()
                                            .gap_0p5()
                                            .opacity(0.0)
                                            .transition(Moves::OPACITY, 150, Curve::Default)
                                            .group_focus_within("row", |look| look.opacity(1.0))
                                            .group_hover("row", |look| look.opacity(1.0)),
                                    )
                                    .child(
                                        TooltipTrigger::new()
                                            .look(action_button_look())
                                            .handle(TooltipStore::from(action_hint))
                                            .payload(TooltipPayload::new(RowAction::ReadToggle))
                                            .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                                            .aria_label(read_label)
                                            .on_click({
                                                let item_id = item_id;
                                                move |_| on_toggle_read.call(item_id)
                                            })
                                            .when(is_unread, |parent| {
                                                parent.child(
                                                    CheckIcon::new().look(Look::new().size_3p5()),
                                                )
                                            })
                                            .when(!is_unread, |parent| {
                                                parent.child(
                                                    MailIcon::new().look(Look::new().size_3p5()),
                                                )
                                            }),
                                    )
                                    .child(
                                        TooltipTrigger::new()
                                            .look(action_button_look())
                                            .handle(TooltipStore::from(action_hint))
                                            .payload(TooltipPayload::new(RowAction::Archive))
                                            .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                                            .aria_label("Archive")
                                            .on_click(move |_| on_archive.call(item_id))
                                            .child(ArchiveIcon::new().look(Look::new().size_3p5())),
                                    )
                                    .child(
                                        Tooltip::new()
                                            .handle(TooltipStore::from(action_hint))
                                            .child(
                                                TooltipContent::new()
                                                    .glide(true)
                                                    .when_some(hint, |parent, label| {
                                                        parent.child(label)
                                                    }),
                                            ),
                                    ),
                            ),
                    ),
            )
            .carried(presence)
    }
}
