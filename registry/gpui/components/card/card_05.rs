use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::frames::{use_box, use_running_time};
use ndekoui_gpui::html::{self, WebKey};
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, PauseIcon, PlayIcon, TextQuoteIcon};
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};

use super::parts::deck::wrap_index;
use super::parts::keys::{side_step_of, use_in_view, use_keyboard_arrival};
use super::parts::people::{AMARA, JONAS, MEI, RAFAEL};
use super::parts::sample_note::SampleNote;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoryQuote {
    pub id: &'static str,
    pub text: &'static str,
    pub author: &'static str,
    pub role: &'static str,
    pub company: &'static str,
}

const DEFAULT_DURATION_MS: f64 = 6000.0;

fn dot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .size_1p5()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
        .when_data("current=true", |look| look.bg(theme().foreground))
}

fn side_hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("story", |look| look.opacity(1.0))
        .group_focus_visible("story", |look| look.opacity(1.0))
}

fn root_look() -> Look {
    Look::new()
        .group("story")
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const IN_VIEW_AMOUNT: f64 = 0.3;

struct StoryRing {
    key: Key,
    duration_ms: f64,
    is_running: bool,
    on_done: EventHandler<()>,
}

component!(StoryRing);

impl StoryRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            duration_ms: 0.0,
            is_running: false,
            on_done: Callback::new(|_| {}),
        }
    }

    pub fn duration_ms(mut self, duration_ms: f64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn on_done(mut self, on_done: impl Fn(()) + 'static) -> Self {
        self.on_done = Callback::new(on_done);
        self
    }
}

impl RenderOnce for StoryRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            duration_ms,
            is_running,
            on_done,
            ..
        } = self;

        let elapsed_ms = use_running_time(window, cx, is_running);
        let is_done = use_hook(window, cx, || CopyValue::new(false));
        let ends_now = elapsed_ms >= duration_ms && !is_done.get();
        if ends_now {
            is_done.set(true);
            spawn(async move { on_done.call(()) });
        }
        TimerRing::new()
            .look(Look::new().text_color(theme().foreground))
            .size(TimerRingSize::Around)
            .from(0.0)
            .share(1.0)
            .seconds(duration_ms / 1000.0)
            .is_running(is_running)
    }
}

struct QuoteFigure {
    key: Key,
    quote: StoryQuote,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(QuoteFigure);

impl QuoteFigure {
    #[track_caller]
    pub fn new(quote: StoryQuote, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            quote,
            presence,
            motion,
        }
    }
}

impl RenderOnce for QuoteFigure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            quote,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(9.0))
                    .flex_col()
                    .justify_between()
                    .gap_4(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::MEDIUM)
                            .balance(),
                    )
                    .child(quote.text),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(Avatar::new().seed(quote.author.to_string()))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .block()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(quote.author),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(Look::new().truncate()).child(quote.role))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .items_center()
                                                    .gap_1p5(),
                                            )
                                            .child(
                                                CompanyMark::new()
                                                    .seed(quote.company.to_string())
                                                    .size(CompanyMarkSize::Sm),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().truncate())
                                                    .child(quote.company),
                                            ),
                                    ),
                            ),
                    ),
            )
            .carried(presence)
    }
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Play the quotes";
    }
    "Pause the quotes"
}

fn paused_message_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Quotes paused";
    }
    "Quotes playing"
}

fn keys_hint_of(can_play: bool) -> &'static str {
    if can_play {
        return "Left and Right arrows step between the quotes, Space plays or pauses them";
    }
    "Left and Right arrows step between the quotes"
}

fn spoken_quote_of(quote: &StoryQuote, position: usize, count: usize) -> String {
    format!(
        "Quote {position} of {count}. {} {}, {} at {}",
        quote.text, quote.author, quote.role, quote.company
    )
}

fn quote_key_of(quote: &StoryQuote) -> &'static str {
    quote.id
}

fn is_space(key: &WebKey) -> bool {
    *key == WebKey::Character(" ".to_string())
}

struct StoryQuotes {
    key: Key,
    quotes: Vec<StoryQuote>,
    duration_ms: f64,
    note: Option<String>,
    label: String,
    look: Option<Look>,
}

component!(StoryQuotes);

#[allow(dead_code)]
impl StoryQuotes {
    #[track_caller]
    pub fn new(quotes: Vec<StoryQuote>) -> Self {
        Self {
            key: Key::here(),
            quotes,
            duration_ms: DEFAULT_DURATION_MS,
            note: None,
            label: "Quotes".to_string(),
            look: None,
        }
    }

    pub fn duration_ms(mut self, duration_ms: f64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for StoryQuotes {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            quotes,
            duration_ms,
            note,
            label,
            look,
            ..
        } = self;

        let hint_id = use_id(window, cx);
        let index = use_signal(window, cx, || 0_isize);
        let is_paused = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let place = use_box(window, cx);
        let card_name = format!("story={hint_id}");
        let card_selector = format!("[data-story=\"{hint_id}\"]");
        let is_in_view = use_in_view(window, cx, card_selector.clone(), IN_VIEW_AMOUNT);
        let is_visible = use_document_visible(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let hold = use_callback(window, cx, {
            let is_paused = is_paused.clone();
            move |_: ()| is_paused.set(true)
        });
        use_keyboard_arrival(window, cx, card_selector, hold);
        let count = quotes.len();
        let active_index = wrap_index(index(), count);
        let stepped_quotes = quotes.clone();
        let step = use_callback(window, cx, {
            let announcement = announcement.clone();
            let count = count.clone();
            let index = index.clone();
            let is_paused = is_paused.clone();
            move |direction: isize| {
                let current = wrap_index(*index.peek(), count) as isize;
                let stepped = current + direction;
                let next_index = wrap_index(stepped, count);
                let next_position = next_index + 1;
                index.set(next_index as isize);
                is_paused.set(true);
                let Some(next_quote) = stepped_quotes.get(next_index) else {
                    return;
                };
                let spoken = spoken_quote_of(next_quote, next_position, count);
                announcement.set(spoken);
            }
        });
        let toggle_pause = use_callback(window, cx, {
            let announcement = announcement.clone();
            let is_paused = is_paused.clone();
            move |_: ()| {
                let will_pause = !*is_paused.peek();
                is_paused.set(will_pause);
                let message = paused_message_of(will_pause);
                announcement.set(message.to_string());
            }
        });
        let Some(quote) = quotes.get(active_index).copied() else {
            return div()
                .look(
                    Look::new()
                        .hairline_border()
                        .border_color(theme().foreground.opacity(0.2))
                        .text_color(theme().muted_foreground)
                        .flex()
                        .h_40()
                        .w_full()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_xl)
                        .border_dashed()
                        .text_size(px(13.0)),
                )
                .child("No quotes yet")
                .into_any_element();
        };
        let list = use_swap(window, cx, &quote, quote_key_of);
        let rows = list.rows();
        let paused = is_paused();
        let reduces_motion = should_reduce_motion();
        let is_on_screen = is_in_view() && is_visible();
        let is_running = is_on_screen && !paused;
        let can_play = !reduces_motion;
        let keys_hint = keys_hint_of(can_play);
        let rise = rise_presence_of(reduces_motion);
        let advance = {
            let active_index = active_index.clone();
            move |_: ()| {
                let current = active_index as isize;
                let stepped = current + 1;
                let next_index = wrap_index(stepped, count);
                index.set(next_index as isize);
            }
        };
        let step_from_side = {
            let step = step.clone();
            move |event: ClickEvent| {
                let Some(pressed_at) = event.mouse_position() else {
                    return;
                };
                let area = place.get().unwrap_or_default();
                let is_on_left = pressed_at.x < area.center().x;
                let direction = if is_on_left { -1 } else { 1 };
                step.call(direction);
            }
        };
        let act_on_keys = {
            let can_play = can_play.clone();
            let step = step.clone();
            let toggle_pause = toggle_pause.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let direction = side_step_of(&key);
                if direction != 0 {
                    prevent_default();
                    step.call(direction as isize);
                    return;
                }
                let can_pause = is_space(&key) && can_play;
                if can_pause {
                    prevent_default();
                    toggle_pause.call(());
                }
            }
        };
        let keep_space = move |event: KeyDownEvent| {
            if is_space(&html::key_of(&event)) {
                stop_propagation();
            }
        };
        let caller_looks = look.unwrap_or_default();
        let looks = cn([root_look(), focus_ring(), caller_looks]);
        let start_hint = cn([side_hint_look(), Look::new().left_0p5()]);
        let end_hint = cn([side_hint_look(), Look::new().right_0p5()]);
        let swap_key = paused.to_string();
        html::tag()
            .look(looks)
            .role(Role::Group)
            .aria_label(label)
            .tabindex(0)
            .on_click(step_from_side)
            .on_key_down(act_on_keys)
            .data(card_name, true)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_6()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    )
                                    .child(TextQuoteIcon::new().look(Look::new().size_3p5())),
                            )
                            .when_some(note, |parent, text| {
                                parent.child(
                                    SampleNote::new().look(Look::new().truncate()).text(text),
                                )
                            }),
                    )
                    .when(can_play, |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mr_neg_1p5()
                                        .rounded_full(),
                                )
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label(pause_label_of(paused))
                                .on_click(move |_: ClickEvent| {
                                    stop_propagation();
                                    toggle_pause.call(());
                                })
                                .on_key_down(keep_space)
                                .children([quote.id].into_iter().map(|id| {
                                    StoryRing::new()
                                        .key(id)
                                        .duration_ms(duration_ms)
                                        .is_running(is_running)
                                        .on_done(advance)
                                }))
                                .child(Swap::new().swap_key(swap_key).content(move || {
                                    Roots::new()
                                        .when(paused, |parent| {
                                            parent.child(PlayIcon::new().look(Look::new().size_3()))
                                        })
                                        .when(!paused, |parent| {
                                            parent
                                                .child(PauseIcon::new().look(Look::new().size_3()))
                                        })
                                })),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().relative().min_h(rems(9.0)))
                    .children(
                        rows.into_iter()
                            .map(|row| QuoteFigure::new(row.item, row.presence, rise).key(row.key)),
                    ),
            )
            .child(div().look(Look::new().flex().gap_1p5()).children(
                quotes.iter().enumerate().map(|(position, candidate)| {
                    div()
                        .id(candidate.id)
                        .look(dot_look())
                        .data("current=true", position == active_index)
                }),
            ))
            .child(
                div()
                    .look(start_hint)
                    .child(ChevronLeftIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(end_hint)
                    .child(ChevronRightIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(html::tag().id(hint_id).child(keys_hint))
                    .child(
                        html::button()
                            .tabindex(-1)
                            .on_click({
                                let step = step.clone();
                                move |_: ClickEvent| {
                                    stop_propagation();
                                    step.call(-1);
                                }
                            })
                            .child("Previous quote"),
                    )
                    .child(
                        html::button()
                            .tabindex(-1)
                            .on_click(move |_: ClickEvent| {
                                stop_propagation();
                                step.call(1);
                            })
                            .child("Next quote"),
                    ),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(place.probe())
            .into_any_element()
    }
}

fn quotes() -> Vec<StoryQuote> {
    vec![
        StoryQuote {
            id: "board",
            text: "We stopped asking who is working on what. The board answers before the question comes up.",
            author: AMARA.name,
            role: AMARA.role,
            company: AMARA.company,
        },
        StoryQuote {
            id: "reviews",
            text: "Reviews used to wait for a meeting. Now a change gets read the hour it lands.",
            author: JONAS.name,
            role: JONAS.role,
            company: JONAS.company,
        },
        StoryQuote {
            id: "handoff",
            text: "The handoff notes come from the task itself, so a design review starts on the work.",
            author: MEI.name,
            role: MEI.role,
            company: MEI.company,
        },
        StoryQuote {
            id: "timeline",
            text: "Support reads the same timeline as engineering. One tool fewer to check before a reply.",
            author: RAFAEL.name,
            role: RAFAEL.role,
            company: RAFAEL.company,
        },
    ]
}

pub struct Card05 {
    key: Key,
}

component!(Card05);
ndekoui_gpui::default_new!(Card05);

#[allow(dead_code)]
impl Card05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(rems(15.5)).w_full().max_w(rems(22.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(StoryQuotes::new(quotes()).note("Sample quote"))
            .child(kept.probe())
    }
}
