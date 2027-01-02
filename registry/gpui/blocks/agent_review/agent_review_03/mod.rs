pub mod data;
pub mod document;
pub mod fields;
pub mod session;

use gpui::{Bounds, ClickEvent, Pixels, Role};
use ndekoui_gpui::icons::FileTextIcon;
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::page;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::data::{DOCUMENT_NAME, FIELDS, FieldId, field_of};
use self::document::{DocumentPage, PointHandlers};
use self::fields::{FieldList, JsonPanel, SchemaPanel};
use self::session::{
    ExtractAction, ExtractState, ExtractTab, LOOP_AFTER_MS, SAVE_MS, initial, is_reading_done,
    pending_count_of, reducer, resting, script,
};

const THREAD_TRAVEL: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

fn tab_segments() -> Vec<Segment> {
    vec![
        Segment::new("fields", "Fields"),
        Segment::new("json", "JSON"),
        Segment::new("schema", "Schema"),
    ]
}

fn page_segments() -> Vec<Segment> {
    vec![Segment::new("1", "Page 1"), Segment::new("2", "Page 2")]
}

fn save_labels() -> MorphLabels {
    MorphLabels::new("Accept all", "Saving", "Saved")
}

fn page_of(value: &str) -> u8 {
    if value == "2" {
        return 2;
    }
    1
}

fn tab_of(value: &str) -> ExtractTab {
    if value == "json" {
        return ExtractTab::Json;
    }
    if value == "schema" {
        return ExtractTab::Schema;
    }
    ExtractTab::Fields
}

fn status_of(state: &ExtractState) -> String {
    if state.save == MorphState::Done {
        return String::from("Saved to your records");
    }
    if !is_reading_done(state) {
        return format!("Reading page {}", state.page);
    }
    let pending = pending_count_of(state);
    if pending == 0 {
        return String::from("Every value is checked");
    }
    if pending == 1 {
        return String::from("1 value needs a look");
    }
    format!("{pending} values need a look")
}

fn active_of(
    hovered: Option<FieldId>,
    pointed: Option<FieldId>,
    is_autoplaying: bool,
) -> Option<FieldId> {
    if hovered.is_some() {
        return hovered;
    }
    if is_autoplaying {
        return pointed;
    }
    None
}

fn can_accept_of(state: &ExtractState) -> bool {
    let has_pending = pending_count_of(state) > 0;
    is_reading_done(state) && !has_pending
}

const AROUND_THREAD: &str = "review-thread";

/// The line from the middle right of the printed value to the middle left of its row.
fn thread_of(from: Bounds<Pixels>, to: Bounds<Pixels>) -> Option<String> {
    let start_x = f32::from(from.right());
    let end_x = f32::from(to.left());
    if end_x <= start_x {
        return None;
    }
    let start_y = f32::from(from.center().y);
    let end_y = f32::from(to.center().y);
    let bend_x = (start_x + end_x) / 2.0;
    Some(format!(
        "M {start_x} {start_y} C {bend_x} {start_y}, {bend_x} {end_y}, {end_x} {end_y}"
    ))
}

/// Draws itself from the page to the row each time another value is pointed at.
struct Thread {
    key: Key,
    active_id: FieldId,
}

component!(Thread);

impl Thread {
    #[track_caller]
    fn new(active_id: FieldId) -> Self {
        Self {
            key: Key::here(),
            active_id,
        }
    }
}

impl RenderOnce for Thread {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.active_id.key();
        let printed = format!("review-box={id}");
        let row = format!("row={id}");
        let from = page::use_place_in(window, cx, &printed, AROUND_THREAD);
        let to = page::use_place_in(window, cx, &row, AROUND_THREAD);
        let line = from.zip(to).and_then(|(from, to)| thread_of(from, to));
        let is_placed = line.is_some();
        let goal = f64::from(u8::from(is_placed));
        let drawn = use_moving_value(window, cx, goal, &THREAD_TRAVEL, 0.0);
        let left = match prefers_reduced_motion(cx) {
            true => 0.0,
            false => 1.0 - drawn,
        };

        paint::vector_of_box()
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .inset_0()
                    .hidden()
                    .size_full()
                    .overflow_visible()
                    .at_container(px(768.0), |look| look.block()),
            )
            .data("aria-hidden", true)
            .when_some(line, |parent, line| {
                parent.shape(
                    paint::path(&line)
                        .look(Look::new().stroke(theme().primary).stroke_width(px(1.5)))
                        .attribute("fill", "none")
                        .attribute("stroke-linecap", "round")
                        .attribute("pathLength", 1)
                        .attribute("stroke-dasharray", 1)
                        .attribute("stroke-dashoffset", left),
                )
            })
    }
}

pub struct AgentReview03 {
    key: Key,
}

component!(AgentReview03);
ndekoui_gpui::default_new!(AgentReview03);

#[allow(dead_code)]
impl AgentReview03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentReview03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let hovered = use_signal(window, cx, || None::<FieldId>);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let active_id = active_of(hovered(), state.pointed, is_autoplaying);
        let tab_key = state.tab.value();
        let thread_key = format!("{active_id:?}-{}-{tab_key}-{}", state.page, state.shown);
        let point = use_callback(window, cx, move |id: Option<FieldId>| hovered.set(id));
        let pick = use_callback(window, cx, move |id: FieldId| {
            let field = field_of(id);
            session.act(ExtractAction::Page(field.page));
            session.act(ExtractAction::Tab(ExtractTab::Fields));
        });
        let status = status_of(&state);
        let message = spoken_unless(is_autoplaying, &status).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let can_accept = can_accept_of(&state);
        let is_accept_pressed = pressed == Some("accept");
        let accept_look = pressed_solid_of(is_accept_pressed);
        let page_value = state.page.to_string();
        let tab_value = state.tab.value();
        let change_page = move |value: String| {
            let page = page_of(&value);
            session.act(ExtractAction::Page(page));
        };
        let change_tab = move |value: String| {
            let tab = tab_of(&value);
            session.act(ExtractAction::Tab(tab));
        };
        let accept = move |_: ClickEvent| {
            session.act(ExtractAction::Saving);
            let finish = move || session.act(ExtractAction::Saved);
            timeouts.schedule(finish, SAVE_MS);
        };
        let handlers = PointHandlers {
            active_id,
            shown: state.shown,
            on_point: point.clone(),
            on_pick: pick.clone(),
        };
        let field_count = FIELDS.len();

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full()
                            .p_3()
                            .at_container(px(768.0), |look| look.p_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_4(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .keycap_3d()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .size_7()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(theme().radius_md),
                                            )
                                            .data("aria-hidden", true)
                                            .child(FileTextIcon::new().look(Look::new().size_3p5())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_40()
                                                    .flex_1()
                                                    .flex_col()
                                                    .line_height(relative(1.25)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .font_family(MONO)
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(DOCUMENT_NAME),
                                            )
                                            .child(
                                                Swap::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .swap_key(status.clone())
                                                    .content(move || status.clone()),
                                            ),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay(move |_| session.restart())
                                            .label("Read it again"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .at_container(
                                                px(768.0),
                                                |look| look.flex_row().items_start().gap_10(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.03))
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_3()
                                                    .rounded(theme().radius_xl)
                                                    .p_3(),
                                            )
                                            .role(Role::Region)
                                            .aria_label("Document")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().flex().items_center().justify_between().gap_2(),
                                                    )
                                                    .child(
                                                        Segments::new()
                                                            .label("Page")
                                                            .value(page_value)
                                                            .segments(page_segments())
                                                            .on_value_change(change_page),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("2 pages"),
                                                    ),
                                            )
                                            .child(DocumentPage::new(handlers).page(state.page)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().card)
                                                    .ring(theme().hairline, theme().border)
                                                    .flex()
                                                    .flex_col()
                                                    .gap_3()
                                                    .rounded(theme().radius_xl)
                                                    .p_3()
                                                    .shadow_css(
                                                        &[
                                                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                                .blur_radius(px(2.0)),
                                                        ],
                                                    )
                                                    .at_container(
                                                        px(768.0),
                                                        |look| look.w(rems(22.0)).flex_shrink_0(),
                                                    )
                                                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                                            )
                                            .role(Role::Region)
                                            .aria_label("Extraction")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().flex().items_center().justify_between().gap_2(),
                                                    )
                                                    .child(
                                                        Segments::new()
                                                            .label("View")
                                                            .value(tab_value)
                                                            .segments(tab_segments())
                                                            .on_value_change(change_tab),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(format!("{} of {field_count}", state.shown)),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_h(rems(13.0)))
                                                    .when(
                                                        state.tab == ExtractTab::Fields,
                                                        |parent| {
                                                            parent
                                                                .child(
                                                                    FieldList::new(state.clone())
                                                                        .when_some(
                                                                            active_id,
                                                                            |parent, active_id| parent.active_id(active_id),
                                                                        )
                                                                        .when_some(
                                                                            pressed,
                                                                            |parent, pressed| parent.pressed(pressed),
                                                                        )
                                                                        .on_point(move |event| point.call(event))
                                                                        .on_pick(move |event| pick.call(event))
                                                                        .on_confirm(move |id: FieldId| session.act(ExtractAction::Confirmed(id)))
                                                                        .on_edit(move |(id, value): (FieldId, String)| {
                                                                                session.act(ExtractAction::Edited(id, value));
                                                                            }),
                                                                )
                                                        },
                                                    )
                                                    .when(
                                                        state.tab == ExtractTab::Json,
                                                        |parent| parent.child(JsonPanel::new(state.clone())),
                                                    )
                                                    .when(
                                                        state.tab == ExtractTab::Schema,
                                                        |parent| parent.child(SchemaPanel::new()),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().flex().items_center().justify_between().gap_3(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("Illustrative confidence"),
                                                    )
                                                    .child(
                                                        MorphButton::new()
                                                            .look(accept_look)
                                                            .r#type("button")
                                                            .size(ButtonSize::Sm)
                                                            .state(state.save)
                                                            .labels(save_labels())
                                                            .disabled(!can_accept)
                                                            .on_click(accept),
                                                    ),
                                            ),
                                    )
                                    .child(page::name_place(AROUND_THREAD))
                                    .when_some(active_id, |parent, active_id| {
                                        parent.child(Thread::new(active_id).key(thread_key))
                                    }),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}
