use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::html::ResizeEvent;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use super::parts::glyphs::PersonAvatar;
use super::parts::motion_parts::Swap;
use super::parts::people::{actor_name_of, person_of};
use super::parts::time::relative_time_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Segment {
    text: &'static str,
    is_mention: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QuotedEvent {
    id: &'static str,
    actor_id: &'static str,
    at: &'static str,
    action: &'static str,
    task_key: &'static str,
    quote: &'static [Segment],
}

const EVENTS: [QuotedEvent; 3] = [
    QuotedEvent {
        id: "q1",
        actor_id: "sana",
        at: "2026-11-05T10:46:00",
        action: "mentioned you in a comment on",
        task_key: "MOS-217",
        quote: &[
            Segment {
                text: "@Amara",
                is_mention: true,
            },
            Segment {
                text: " the quarterly report filters now keep their values when you switch between teams. The saved views still forget the date range though, so I left that part for a follow-up task. Could you check whether finance needs the range saved before Friday, or whether the follow-up can wait for the next cycle?",
                is_mention: false,
            },
        ],
    },
    QuotedEvent {
        id: "q2",
        actor_id: "leo",
        at: "2026-11-05T09:58:00",
        action: "replied to your comment on",
        task_key: "MOS-214",
        quote: &[Segment {
            text: "Agreed, the totals row goes last. I will ship the column picker today and keep the totals for tomorrow morning.",
            is_mention: false,
        }],
    },
    QuotedEvent {
        id: "q3",
        actor_id: "tomas",
        at: "2026-11-04T16:12:00",
        action: "mentioned you in a comment on",
        task_key: "MOS-209",
        quote: &[
            Segment {
                text: "The refund copy reads well. ",
                is_mention: false,
            },
            Segment {
                text: "@Amara",
                is_mention: true,
            },
            Segment {
                text: ", can the second paragraph lose the legal wording? Support says people stop reading there, and the same terms already sit behind the link at the foot of the page, so nothing is lost if we cut it.",
                is_mention: false,
            },
        ],
    },
];

/// Two lines of a quote.
const CUT_HEIGHT: f64 = 40.0;

fn quote_look() -> Look {
    Look::new().text_size(px(13.0)).line_height(rems(1.25))
}

/// The whole quote, unseen behind the cut one: its height tells whether something is cut.
fn whole_quote_look() -> Look {
    cn([
        quote_look(),
        Look::new().absolute().top_0().left_0().w_full().invisible(),
    ])
}

fn mention_look() -> Look {
    let theme = theme();
    let mut tint = 0.1;
    if theme.is_dark {
        tint = 0.2;
    }
    Look::new()
        .bg(theme.primary.opacity(tint))
        .text_color(theme.primary_ink)
        .rounded(px(4.0))
        .px_0p5()
        .font_weight(FontWeight::MEDIUM)
}

fn toggle_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .mt_1()
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn quote_look_of(is_open: bool) -> Look {
    if is_open {
        return quote_look();
    }
    cn([quote_look(), Look::new().line_clamp(2)])
}

fn toggle_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Show less";
    }
    "Show more"
}

fn segment_look_of(segment: &Segment) -> Option<Look> {
    if segment.is_mention {
        return Some(mention_look());
    }
    None
}

struct QuoteText {
    key: Key,
    segments: &'static [Segment],
    is_open: bool,
    text_id: String,
    on_clamp_change: EventHandler<bool>,
}

component!(QuoteText);

impl QuoteText {
    #[track_caller]
    pub fn new(segments: &'static [Segment]) -> Self {
        Self {
            key: Key::here(),
            segments,
            is_open: false,
            text_id: String::new(),
            on_clamp_change: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn text_id(mut self, text_id: impl Into<String>) -> Self {
        self.text_id = text_id.into();
        self
    }

    pub fn on_clamp_change(mut self, on_clamp_change: impl Fn(bool) + 'static) -> Self {
        self.on_clamp_change = Callback::new(on_clamp_change);
        self
    }
}

impl RenderOnce for QuoteText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            segments,
            is_open,
            text_id,
            on_clamp_change,
            ..
        } = self;

        let measure = move |event: ResizeEvent| {
            let Ok(whole) = event.get_border_box_size();
            let overflows = whole.height > CUT_HEIGHT + 1.0;
            on_clamp_change.call(overflows);
        };
        let words = move || {
            segments.iter().map(|segment| {
                div()
                    .look(segment_look_of(segment).unwrap_or_default())
                    .child(segment.text)
            })
        };
        let quote = html::tag()
            .child("")
            .look(quote_look_of(is_open))
            .id(text_id)
            .children(words());
        let whole_quote = html::tag()
            .child("")
            .look(whole_quote_look())
            .data("aria-hidden", true)
            .on_resize(measure)
            .children(words());
        div()
            .look(Look::new().relative())
            .child(quote)
            .child(whole_quote)
    }
}

struct QuotedEntry {
    key: Key,
    event: QuotedEvent,
}

component!(QuotedEntry);

impl QuotedEntry {
    #[track_caller]
    pub fn new(event: QuotedEvent) -> Self {
        Self {
            key: Key::here(),
            event,
        }
    }
}

impl RenderOnce for QuotedEntry {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { event, .. } = self;

        let is_open = use_signal(window, cx, || false);
        let is_clamped = use_signal(window, cx, || false);
        let open = is_open();
        let text_id = use_id(window, cx);
        let shows_toggle = is_clamped() || open;
        let label = toggle_label_of(open);
        div()
            .look(Look::new().flex().gap_3().py_2p5())
            .child(
                PersonAvatar::new(person_of(event.actor_id))
                    .look(Look::new().size_7().text_size(px(10.0))),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().justify_between().gap_3())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(actor_name_of(event.actor_id)),
                                    )
                                    .child(format!(" {} ", event.action))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .tabular(),
                                            )
                                            .child(event.task_key),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .pt_0p5()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(relative_time_of(event.at)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .mt_1p5()
                                    .rounded(theme().radius_lg)
                                    .px_3()
                                    .py_2(),
                            )
                            .child(
                                AnimatedSize::new().child(
                                    QuoteText::new(event.quote)
                                        .is_open(open)
                                        .text_id(text_id.clone())
                                        .on_clamp_change(move |overflows: bool| {
                                            is_clamped.set(overflows)
                                        }),
                                ),
                            )
                            .when(shows_toggle, |parent| {
                                parent.child(
                                    html::button()
                                        .look(toggle_look())
                                        .aria_expanded(open)
                                        .on_click(move |_| is_open.set(!open))
                                        .child(
                                            AnimatedSize::new()
                                                .r#as(AnimatedSizeAs::Span)
                                                .axis(SizeAxis::Width)
                                                .child(
                                                    Swap::new()
                                                        .swap_key(label)
                                                        .content(move || label),
                                                ),
                                        ),
                                )
                            }),
                    ),
            )
    }
}

pub struct Activity07 {
    key: Key,
}

component!(Activity07);
ndekoui_gpui::default_new!(Activity07);

#[allow(dead_code)]
impl Activity07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Activity07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Mentions and replies")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Mentions and replies"),
            )
            .child(
                div().look(Look::new().mt_1()).role(Role::List).children(
                    EVENTS
                        .into_iter()
                        .map(|event| QuotedEntry::new(event).key(event.id)),
                ),
            )
    }
}
