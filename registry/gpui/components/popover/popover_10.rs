use gpui::{Bounds, KeyDownEvent, Pixels, Point, canvas, fill, point, size};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::focus_trap::InitialFocusTarget;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::SmileIcon;
use ndekoui_gpui::motion::{CubicBezier, Target, Transition, use_entrance, use_moving_look};
use ndekoui_gpui::popover::{
    Align, InteractionType, OpenChangeReason, PopoverPopup, PopoverPortal, PopoverPositioner,
    PopoverRoot, PopoverTrigger, Side,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::lib::recipes::{ControlSize, control_recipe, popup_transition};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;

use super::parts::emoji_data::{Cell, EmojiItem, matching_emoji};
use super::parts::emoji_field::{EmojiField, use_emoji_field_handle};

const INITIAL_TEXT: &str = "Great work on the launch ";

const PARTY: &str = "\u{1F389}";

const ROCKET: &str = "\u{1F680}";

const HEART: &str = "\u{2764}\u{FE0F}";

fn message_look() -> Look {
    let row = Look::new().flex().items_center().cursor_text().pr_10();
    cn([control_recipe(), ControlSize::default().look(), row])
}

fn trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_0p5()
        .top_0p5()
        .size_7()
        .hover(|look| look.text_color(theme().foreground))
}

fn popup_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w(rems(18.5))
        .flex_col()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_3()
        .text_size(px(13.0))
}

fn flying_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .z(70)
        .flex()
        .size(px(FLIGHT_SIZE_PX as f32))
        .items_center()
        .justify_center()
        .text_xl()
        .line_height(rems(1.75))
}

const FLIGHT_SIZE_PX: f64 = 36.0;

const FLIGHT_MS: u64 = 420;

const FLIGHT: Transition = Transition::tween(0.42, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const LANDING_GAP_PX: f64 = 8.0;

const GHOST_TOP: Pixels = px(7.0);

const GHOST_HEIGHT: Pixels = px(18.0);

#[derive(Clone, Debug, PartialEq)]
struct Draft {
    text: String,
    caret: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    id: u32,
    glyph: &'static str,
    from: Cell,
    to: Cell,
}

fn rest_draft() -> Draft {
    let text = INITIAL_TEXT.to_string();
    let caret = INITIAL_TEXT.chars().count();
    Draft { text, caret }
}

/// The caret counts characters.
fn byte_of(text: &str, caret: usize) -> usize {
    let after = text.char_indices().nth(caret);
    after.map_or(text.len(), |(byte, _)| byte)
}

fn with_inserted(draft: &Draft, glyph: &str) -> Draft {
    let at = byte_of(&draft.text, draft.caret);
    let (before, after) = draft.text.split_at(at);
    let text = format!("{before}{glyph}{after}");
    let caret = draft.caret + glyph.chars().count();
    Draft { text, caret }
}

/// Notes where the caret of the message is, and draws it while the emoji field has the focus.
fn ghost_caret(
    selector: String,
    draft: &Draft,
    caret_at: CopyValue<Option<Point<Pixels>>>,
    is_shown: bool,
) -> impl IntoElement {
    let before = 0..byte_of(&draft.text, draft.caret);
    let paint = move |frame: Bounds<Pixels>, (), window: &mut Window, cx: &mut App| {
        let boxes = page::text_boxes_on(&selector, before, cx);
        let left = boxes.last().map_or(frame.left() + px(10.0), Bounds::right);
        caret_at.set(Some(point(left, frame.center().y)));
        if !is_shown {
            return;
        }
        let ghost = Bounds {
            origin: point(left, frame.top() + GHOST_TOP),
            size: size(px(1.0), GHOST_HEIGHT),
        };
        window.paint_quad(fill(ghost, theme().foreground.opacity(0.6)));
    };
    canvas(|_, _, _| (), paint).absolute().inset_0()
}

fn cell_in(area: Bounds<Pixels>, spot: Point<Pixels>) -> Cell {
    let from_corner = spot - area.origin;
    Cell {
        x: f64::from(from_corner.x),
        y: f64::from(from_corner.y),
    }
}

fn keep_caret(selector: &str, draft: Signal<Draft>) {
    page::with_selection_on(selector, move |caret, _| {
        let is_same = draft.peek().caret == caret;
        if !is_same {
            draft.write().caret = caret;
        }
    });
}

pub struct Popover10 {
    key: Key,
}

component!(Popover10);
ndekoui_gpui::default_new!(Popover10);

#[allow(dead_code)]
impl Popover10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, rest_draft);
        let query = use_signal(window, cx, String::new);
        let is_open = use_signal(window, cx, || true);
        let focuses_on_open = use_signal(window, cx, || false);
        let is_focused = use_signal(window, cx, || false);
        let flights = use_signal(window, cx, Vec::<Flight>::new);
        let announcement = use_signal(window, cx, String::new);
        let flight_count = use_hook(window, cx, || CopyValue::new(0_u32));
        let search_id = use_id(window, cx);
        let field = use_emoji_field_handle(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let items = matching_emoji(&query());
        let shows_ghost = is_open() && !is_focused();
        let typing = TypingOptions {
            start_after: 300.0,
            character_ms: 110.0,
        };
        let mut steps = vec![
            AutoplayStep::new(2600.0, {
                let field = field.clone();
                move || field.glide_to(PARTY)
            }),
            AutoplayStep::new(1100.0, {
                let field = field.clone();
                move || field.pick(PARTY)
            }),
            AutoplayStep::new(1900.0, {
                let field = field.clone();
                move || field.glide_to(ROCKET)
            }),
            AutoplayStep::new(1100.0, {
                let field = field.clone();
                move || field.pick(ROCKET)
            }),
            AutoplayStep::new(1700.0, hold),
        ];
        steps.extend(typing_steps(
            "heart",
            {
                let query = query.clone();
                move |typed| query.set(typed)
            },
            typing,
        ));
        steps.push(AutoplayStep::new(1100.0, {
            let field = field.clone();
            move || field.pick(HEART)
        }));
        steps.push(AutoplayStep::new(1600.0, {
            let query = query.clone();
            move || query.set(String::new())
        }));
        steps.push(AutoplayStep::new(1800.0, hold));
        let start_over = {
            let draft = draft.clone();
            let flights = flights.clone();
            let is_open = is_open.clone();
            let query = query.clone();
            move || {
                draft.set(rest_draft());
                query.set(String::new());
                flights.set(Vec::new());
                is_open.set(true);
            }
        };
        let options = AutoplayOptions::new()
            .loop_after(2000.0)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let area = use_box(window, cx);
        let caret_at = use_hook(window, cx, || CopyValue::new(None::<Point<Pixels>>));
        let field_id = use_id(window, cx);
        let message_field = format!("#{field_id}");
        let current_draft = draft();
        let land = use_callback(window, cx, {
            let draft = draft.clone();
            let flights = flights.clone();
            move |(id, glyph): (u32, &'static str)| {
                flights.write().retain(|flight| flight.id != id);
                let current = draft.cloned();
                draft.set(with_inserted(&current, glyph));
            }
        });
        let change_open = use_callback(window, cx, {
            let focuses_on_open = focuses_on_open.clone();
            let is_open = is_open.clone();
            move |(next, _reason): (bool, OpenChangeReason)| {
                if next {
                    focuses_on_open.set(true);
                }
                is_open.set(next);
            }
        });
        let pick_from_field = move |(item, button): (EmojiItem, String)| {
            if !autoplay.is_autoplaying() {
                announcement.set(format!("{} added to the message", item.name));
            }
            let places = (area.get(), page::place_of(&button), caret_at.get());
            let (Some(area), Some(button), Some(caret)) = places else {
                draft.set(with_inserted(&draft.cloned(), item.glyph));
                return;
            };
            if should_reduce_motion() {
                draft.set(with_inserted(&draft.cloned(), item.glyph));
                return;
            }
            let id = flight_count.cloned() + 1;
            flight_count.set(id);
            let flight = Flight {
                id,
                glyph: item.glyph,
                from: cell_in(area, button.center()),
                to: cell_in(area, caret),
            };
            flights.write().push(flight);
        };
        let change_message = move |event: FormEvent| {
            let text = event.value();
            let caret = text.chars().count();
            draft.set(Draft { text, caret });
        };
        let selected_field = message_field.clone();
        let focused_search = search_id.clone();
        let focus_search_on_open = use_callback(window, cx, {
            let focuses_on_open = focuses_on_open.clone();
            move |_: Option<InteractionType>| {
                let focuses = *focuses_on_open.peek();
                if !focuses {
                    return InitialFocusTarget::Unchanged;
                }
                InitialFocusTarget::Element(focused_search.clone())
            }
        });
        let reach_field_from_search = {
            let field = field.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::ArrowDown {
                    return;
                }
                prevent_default();
                field.focus_first();
            }
        };
        let own_trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let own_trigger_look = cn([own_trigger_look, trigger_look()]);
        let own_popup_look = cn([popup_look(), popup_transition()]);
        let shown_flights = flights();
        div()
            .look(cn([
                Look::new().relative().min_h(rems(27.0)).w_full().max_w_80(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                PopoverRoot::new()
                    .open(is_open())
                    .on_open_change(move |event| change_open.call(event))
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                html::input()
                                    .id(field_id)
                                    .look(message_look())
                                    .aria_label("Message")
                                    .value(current_draft.text.clone())
                                    .on_input(change_message)
                                    .on_select(move |()| keep_caret(&selected_field, draft))
                                    .on_focus(move |_| is_focused.set(true))
                                    .on_blur(move |_| is_focused.set(false)),
                            )
                            .child(ghost_caret(
                                message_field,
                                &current_draft,
                                caret_at,
                                shows_ghost,
                            ))
                            .child(
                                PopoverTrigger::new()
                                    .look(own_trigger_look)
                                    .data("slot=button", true)
                                    .aria_label("Add an emoji")
                                    .child(SmileIcon::new().look(Look::new().size_4())),
                            ),
                    )
                    .child(
                        PopoverPortal::new().child(
                            PopoverPositioner::new()
                                .look(Look::new().z(50))
                                .side(Side::Bottom)
                                .align(Align::End)
                                .side_offset(8.0)
                                .child(
                                    PopoverPopup::new()
                                        .look(own_popup_look)
                                        .initial_focus(Callback::new(move |event| {
                                            focus_search_on_open.call(event)
                                        }))
                                        .final_focus(focuses_on_open())
                                        .aria_label("Emoji")
                                        .child(
                                            Input::new()
                                                .id(search_id)
                                                .r#type("search")
                                                .aria_label("Search emoji")
                                                .placeholder("Search emoji")
                                                .value(query())
                                                .on_value_change({
                                                    let query = query.clone();
                                                    move |typed: String| query.set(typed)
                                                })
                                                .on_key_down(reach_field_from_search),
                                        )
                                        .child(
                                            EmojiField::new(items, field)
                                                .query(query())
                                                .on_pick(pick_from_field),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child("Drag to move, tap or press Enter to add"),
                                        ),
                                ),
                        ),
                    ),
            )
            .children(shown_flights.into_iter().map(|flight| {
                FlyingEmoji {
                    key: Key::here(),
                    flight,
                    on_landed: land.clone(),
                }
                .key(flight.id.to_string())
            }))
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
            .child(area.probe())
    }
}

struct FlyingEmoji {
    key: Key,
    flight: Flight,
    on_landed: Callback<(u32, &'static str)>,
}

component!(FlyingEmoji);

impl RenderOnce for FlyingEmoji {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            flight, on_landed, ..
        } = self;

        let half = FLIGHT_SIZE_PX / 2.0;
        let has_left = use_entrance(window, cx);
        use_hook(window, cx, || {
            spawn(async move {
                wait_ms(FLIGHT_MS).await;
                on_landed.call((flight.id, flight.glyph));
            })
        });
        let mut pose = Target {
            x: Some(flight.from.x - half),
            y: Some(flight.from.y - half),
            scale: Some(1.5),
            ..Target::NONE
        };
        if has_left() {
            pose = Target {
                x: Some(flight.to.x + LANDING_GAP_PX - half),
                y: Some(flight.to.y - half),
                scale: Some(0.65),
                ..Target::NONE
            };
        }
        let moving = use_moving_look(window, cx, &pose, &FLIGHT, 0.0, false);
        div()
            .look(cn([flying_look(), moving]))
            .data("aria-hidden", true)
            .child(flight.glyph)
    }
}
