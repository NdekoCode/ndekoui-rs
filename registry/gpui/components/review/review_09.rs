use std::collections::HashMap;

use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, PencilIcon, TriangleAlertIcon};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html, page, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_agent_run::RunScriptStep;
use crate::components::hooks::use_demo_run::{DemoRunOptions, use_demo_run};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, RunStatus, ToolCall, ToolCallPatch,
};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, rise_presence_of, row_presence_of};
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::json_view::JsonView;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::parts::use_container_width::use_container_width;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtractedField {
    pub id: &'static str,
    pub label: &'static str,
    pub key: &'static str,
    pub value: &'static str,
    pub confidence: f64,
    pub reason: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldCheck {
    Confirmed,
    Edited,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FieldStatus {
    Reading,
    Sure,
    Unsure,
    Checked(FieldCheck),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Fields,
    Json,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ThreadBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Thread {
    field_id: &'static str,
    path: String,
    frame: ThreadBox,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Review {
        field: ExtractedField,
        position: usize,
    },
    Accept,
}

type NodeMap = CopyValue<HashMap<&'static str, FocusHandle>>;

const LOW_CONFIDENCE: f64 = 0.8;

const BOX_PAD: f64 = 3.0;

const BEND: f64 = 36.0;

fn region_look() -> Look {
    Look::new()
        .rounded(px(3.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn field_row_look() -> Look {
    Look::new()
        .flex()
        .min_h_11()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_1p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const QUICK_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const GROUP_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

const THREAD_DRAW: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        css: &[("stroke-dasharray", "0 1")],
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        css: &[("stroke-dasharray", "1 1")],
        ..Target::NONE
    },
    exit: FADED,
    transition: Transition::tween(0.35, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

const THREAD_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        css: &[("stroke-dasharray", "1 1")],
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        css: &[("stroke-dasharray", "1 1")],
        ..Target::NONE
    },
    exit: FADED,
    transition: Transition::tween(0.15, EASE_IN_OUT),
    delay: 0.0,
    exit_transition: Transition::tween(0.15, EASE_IN_OUT),
    exit_delay: 0.0,
};

fn is_field_output(value: &JsonValue) -> bool {
    let JsonValue::Object(members) = value else {
        return false;
    };
    let found = members.iter().find(|(key, _)| key == "value");
    matches!(found, Some((_, JsonValue::String(_))))
}

fn has_output(call: Option<&ToolCall>) -> bool {
    let Some(call) = call else {
        return false;
    };
    let Some(output) = &call.output else {
        return false;
    };
    is_field_output(output)
}

fn is_low(field: &ExtractedField) -> bool {
    field.confidence < LOW_CONFIDENCE
}

fn percent_of(confidence: f64) -> i64 {
    let percent = confidence * 100.0;
    percent.round() as i64
}

fn relative_rect_of(rect: Rect, origin: Rect) -> Rect {
    let left = rect.left - origin.left;
    let top = rect.top - origin.top;
    Rect {
        left,
        top,
        width: rect.width,
        height: rect.height,
    }
}

fn padded_box_of(rect: Rect) -> ThreadBox {
    let padding = BOX_PAD * 2.0;
    ThreadBox {
        x: rect.left - BOX_PAD,
        y: rect.top - BOX_PAD,
        width: rect.width + padding,
        height: rect.height + padding,
    }
}

fn side_path_of(field: Rect, frame: ThreadBox) -> String {
    let x1 = field.left;
    let half_field = field.height / 2.0;
    let y1 = field.top + half_field;
    let x2 = frame.x + frame.width;
    let half_box = frame.height / 2.0;
    let y2 = frame.y + half_box;
    let pull1 = x1 - BEND;
    let pull2 = x2 + BEND;
    format!("M {x1} {y1} C {pull1} {y1} {pull2} {y2} {x2} {y2}")
}

fn vertical_path_of(field: Rect, frame: ThreadBox) -> String {
    let x1 = field.left + 14.0;
    let y1 = field.top;
    let half_box = frame.width / 2.0;
    let x2 = frame.x + half_box;
    let y2 = frame.y + frame.height;
    let pull1 = y1 - BEND;
    let pull2 = y2 + BEND;
    format!("M {x1} {y1} C {x1} {pull1} {x2} {pull2} {x2} {y2}")
}

fn thread_of(field_id: &'static str, origin: Rect, field: Rect, region: Rect) -> Thread {
    let field_rect = relative_rect_of(field, origin);
    let region_rect = relative_rect_of(region, origin);
    let frame = padded_box_of(region_rect);
    let region_right = region_rect.left + region_rect.width;
    let is_beside = field_rect.left >= region_right;
    if is_beside {
        let path = side_path_of(field_rect, frame);
        return Thread {
            field_id,
            path,
            frame,
        };
    }
    let path = vertical_path_of(field_rect, frame);
    Thread {
        field_id,
        path,
        frame,
    }
}

fn thread_for(thread: Option<&Thread>, active_id: Option<&str>) -> Option<Thread> {
    let thread = thread?;
    let is_active = Some(thread.field_id) == active_id;
    if !is_active {
        return None;
    }
    Some(thread.clone())
}

fn thread_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return THREAD_FADE;
    }
    THREAD_DRAW
}

async fn rect_of(node: FocusHandle) -> Option<Rect> {
    let rect = page::rect_of(&node).ok()?;
    let measured = Rect {
        left: rect.origin.x,
        top: rect.origin.y,
        width: rect.size.width,
        height: rect.size.height,
    };
    Some(measured)
}

async fn measure(
    field_id: &'static str,
    root: Option<FocusHandle>,
    field: Option<FocusHandle>,
    region: Option<FocusHandle>,
    thread: Signal<Option<Thread>>,
) {
    let (Some(root), Some(field), Some(region)) = (root, field, region) else {
        return;
    };
    let Some(origin) = rect_of(root).await else {
        return;
    };
    let Some(field_rect) = rect_of(field).await else {
        return;
    };
    let Some(region_rect) = rect_of(region).await else {
        return;
    };
    let measured = thread_of(field_id, origin, field_rect, region_rect);
    let thread = thread;
    thread.set(Some(measured));
}

fn keep_node(nodes: NodeMap, id: &'static str, event: FocusHandle) {
    let kept = nodes;
    kept.write().insert(id, event);
}

fn drop_node(nodes: NodeMap, id: &'static str) {
    let kept = nodes;
    let Ok(mut all) = kept.try_write() else {
        return;
    };
    all.remove(id);
}

fn thread_mark(window: &mut Window, cx: &mut App, thread: Thread, presence: PresenceRow) -> Shapes {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let group = use_row_presence(window, cx, presence, GROUP_FADE);
    let is_drawn = use_signal(window, cx, || false);
    use_effect(window, cx, {
        let is_drawn = is_drawn.clone();
        move || is_drawn.set(true)
    });
    let stroke_motion = thread_motion_of(should_reduce_motion());
    let stroke = use_presence(window, cx, is_drawn(), stroke_motion);
    let frame = thread.frame;
    Shapes::new()
        .shape(
            paint::rect(
                frame.x as f32,
                frame.y as f32,
                frame.width as f32,
                frame.height as f32,
                5.0,
            )
            .look(cn([
                Look::new().stroke_width(px(1.25)),
                Look::new().stroke(theme().primary),
                Look::new().fill(theme().primary.opacity(0.1)),
                group.look(),
            ])),
        )
        .when(stroke.is_mounted(), |drawing| {
            drawing.shape(
                paint::path(&thread.path)
                    .look(cn([
                        Look::new().stroke_width(px(1.5)),
                        Look::new().stroke(theme().primary),
                        group.look(),
                        stroke.look(),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("pathLength", "1"),
            )
        })
}

struct ThreadLayer {
    key: Key,
    thread: Option<Thread>,
}

component!(ThreadLayer);

impl ThreadLayer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            thread: None,
        }
    }

    pub fn thread(mut self, thread: Thread) -> Self {
        self.thread = Some(thread);
        self
    }
}

impl RenderOnce for ThreadLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { thread, .. } = self;

        let threads: Vec<Thread> = thread.into_iter().collect();
        let list = use_presence_list(
            window,
            cx,
            &threads,
            |shown: &Thread| shown.field_id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        paint::vector_of_box()
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .inset_0()
                    .z(10)
                    .size_full()
                    .overflow_visible(),
            )
            .data("aria-hidden", true)
            .shapes(rows.into_iter().flat_map(|row| {
                Shapes::new().row(row.key, window, cx, |window, cx| {
                    thread_mark(window, cx, row.item, row.presence)
                })
            }))
    }
}

#[derive(Clone, PartialEq)]
struct Pointing {
    active_id: Option<&'static str>,
    nodes: NodeMap,
    on_enter: EventHandler<&'static str>,
    on_leave: EventHandler<()>,
}

fn region_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
}

struct Region {
    key: Key,
    id: &'static str,
    regions: Pointing,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Region);

impl Region {
    #[track_caller]
    pub fn new(regions: Pointing) -> Self {
        Self {
            key: Key::here(),
            id: "",
            regions,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Region {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Region {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            regions,
            look,
            children,
            ..
        } = self;

        let is_active = regions.active_id == Some(id);
        let looks = cn([region_look(), region_tone_of(is_active), look]);
        html::tag()
            .look(looks)
            .on_mounted({
                let id = id;
                let regions = regions.clone();
                move |event| keep_node(regions.nodes, id, event)
            })
            .on_pointer_enter({
                let regions = regions.clone();
                move |_| regions.on_enter.call(id)
            })
            .on_pointer_leave(move |_| regions.on_leave.call(()))
            .children(children)
    }
}

struct Invoice {
    key: Key,
    regions: Pointing,
}

component!(Invoice);

impl Invoice {
    #[track_caller]
    pub fn new(regions: Pointing) -> Self {
        Self {
            key: Key::here(),
            regions,
        }
    }
}

impl RenderOnce for Invoice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { regions, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .overflow_hidden()
                    .rounded(theme().radius_lg)
                    .p_4()
                    .text_size(px(11.0))
                    .line_height(rems(1.0))
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Figure)
            .aria_label("Invoice from Brightmoor Supply, as scanned")
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                Region::new(regions.clone())
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .id("supplier")
                                    .child("Brightmoor Supply Ltd"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("14 Quay Street, Hull"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .relative()
                                            .w_fit(),
                                    )
                                    .child("VAT ")
                                    .child(
                                        Region::new(regions.clone())
                                            .look(Look::new().font_family(MONO))
                                            .id("vat")
                                            .child("GB 412 7781 06"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hairline_border()
                                                    .border_color(theme().destructive.opacity(0.4))
                                                    .text_color(
                                                        theme().destructive_ink.opacity(0.6),
                                                    )
                                                    .absolute()
                                                    .top_neg_1p5()
                                                    .left(rems(3.5))
                                                    .rotate(-8.0)
                                                    .rounded(theme().radius_sm)
                                                    .px_1()
                                                    .text_size(px(8.0))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .data("aria-hidden", true)
                                            .child("RECEIVED"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap_0p5()
                                    .text_right(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Invoice"),
                            )
                            .child(
                                Region::new(regions.clone())
                                    .look(Look::new().font_family(MONO))
                                    .id("number")
                                    .child("INV-2026-0417"),
                            )
                            .child(
                                html::inline()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Issued ")
                                    .child(
                                        Region::new(regions.clone())
                                            .look(Look::new().text_color(theme().foreground))
                                            .id("issued")
                                            .child("3 Nov 2026"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Due ")
                                    .child(
                                        Region::new(regions.clone())
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .rotate(-3.0)
                                                    .font_family(SERIF)
                                                    .text_size(px(12.0)),
                                            )
                                            .id("due")
                                            .child("19 Nov"),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Bill to"),
                    )
                    .child(div().child("Kestrel Foods GmbH"))
                    .child(
                        html::inline()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Order ")
                            .child(
                                Region::new(regions.clone())
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_family(MONO),
                                    )
                                    .id("po")
                                    .child("PO-88213"),
                            ),
                    ),
            )
            .child(
                html::table()
                    .look(Look::new().w_full().tabular())
                    .child(
                        html::table_part()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(
                                html::table_row()
                                    .child(
                                        html::table_cell()
                                            .look(
                                                Look::new()
                                                    .pb_1()
                                                    .text_left()
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child("Item"),
                                    )
                                    .child(
                                        html::table_cell()
                                            .look(
                                                Look::new()
                                                    .pb_1()
                                                    .text_right()
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child("EUR"),
                                    ),
                            ),
                    )
                    .child(
                        html::table_part()
                            .child(
                                html::table_row()
                                    .look(Look::new().hairline_t().border_color(theme().border))
                                    .child(
                                        html::table_cell()
                                            .look(Look::new().py_1())
                                            .child("40 pallets at the flat fee"),
                                    )
                                    .child(
                                        html::table_cell()
                                            .look(Look::new().py_1().text_right())
                                            .child("736.00"),
                                    ),
                            )
                            .child(
                                html::table_row()
                                    .look(Look::new().hairline_t().border_color(theme().border))
                                    .child(
                                        html::table_cell()
                                            .look(Look::new().py_1())
                                            .child("Handling"),
                                    )
                                    .child(
                                        html::table_cell()
                                            .look(Look::new().py_1().text_right())
                                            .child("184.00"),
                                    ),
                            )
                            .child(
                                html::table_row()
                                    .look(Look::new().hairline_t().border_color(theme().border))
                                    .child(
                                        html::table_cell()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .py_1(),
                                            )
                                            .child("VAT 20%"),
                                    )
                                    .child(
                                        html::table_cell()
                                            .look(Look::new().py_1().text_right())
                                            .child("184.00"),
                                    ),
                            )
                            .child(
                                html::table_row()
                                    .look(
                                        Look::new()
                                            .hairline_t()
                                            .border_color(theme().border)
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        html::table_cell().look(Look::new().py_1()).child("Total"),
                                    )
                                    .child(
                                        html::table_cell()
                                            .look(Look::new().py_1().text_right())
                                            .child(
                                                Region::new(regions.clone())
                                                    .id("total")
                                                    .child("1,104.00"),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                html::inline()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Pay to ")
                    .child(
                        Region::new(regions)
                            .look(Look::new().text_color(theme().foreground).font_family(MONO))
                            .id("iban")
                            .child("GB29 BRMS 6016 1331 9268 19"),
                    ),
            )
    }
}

fn check_word_of(check: FieldCheck) -> &'static str {
    match check {
        FieldCheck::Edited => "Edited",
        FieldCheck::Confirmed => "Confirmed",
    }
}

fn status_of(field: &ExtractedField, is_read: bool, check: Option<FieldCheck>) -> FieldStatus {
    if !is_read {
        return FieldStatus::Reading;
    }
    if let Some(check) = check {
        return FieldStatus::Checked(check);
    }
    if is_low(field) {
        return FieldStatus::Unsure;
    }
    FieldStatus::Sure
}

fn meter_of(status: FieldStatus, percent: i64) -> AnyElement {
    match status {
        FieldStatus::Reading => div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child("Reading")
            .into_any_element(),
        FieldStatus::Unsure => Badge::new()
            .look(Look::new().tabular())
            .variant(BadgeVariant::Warning)
            .child(format!("{percent}% sure"))
            .into_any_element(),
        FieldStatus::Sure => div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(format!("{percent}%"))
            .into_any_element(),
        FieldStatus::Checked(check) => {
            let word = check_word_of(check);
            Badge::new()
                .variant(BadgeVariant::Success)
                .child(CheckIcon::new())
                .child(word)
                .into_any_element()
        }
    }
}

fn field_tone_of(status: FieldStatus, is_active: bool) -> Look {
    if is_active {
        return Look::new().bg(theme().primary.opacity(0.07));
    }
    if status == FieldStatus::Unsure {
        return Look::new().bg(theme().warning.opacity(0.07));
    }
    Look::new()
}

fn field_label_of(field: &ExtractedField, value: &str) -> String {
    let percent = percent_of(field.confidence);
    format!("{}: {value}, {percent}% sure", field.label)
}

struct FieldItem {
    key: Key,
    field: ExtractedField,
    value: String,
    status: FieldStatus,
    presence: PresenceRow,
    pointing: Pointing,
}

component!(FieldItem);

impl FieldItem {
    #[track_caller]
    pub fn new(
        field: ExtractedField,
        status: FieldStatus,
        presence: PresenceRow,
        pointing: Pointing,
    ) -> Self {
        Self {
            key: Key::here(),
            field,
            value: String::new(),
            status,
            presence,
            pointing,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for FieldItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            value,
            status,
            presence,
            pointing,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let nodes = pointing.nodes;
        use_drop(window, cx, {
            let field = field.clone();
            let nodes = nodes.clone();
            move || drop_node(nodes, field.id)
        });
        let percent = percent_of(field.confidence);
        let label = field_label_of(&field, &value);
        let is_reading = status == FieldStatus::Reading;
        let is_active = pointing.active_id == Some(field.id);
        let look = cn([field_row_look(), field_tone_of(status, is_active)]);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                html::tag()
                    .look(look)
                    .tabindex(0)
                    .aria_label(label)
                    .on_mounted({
                        let field = field.clone();
                        move |event| keep_node(nodes, field.id, event)
                    })
                    .on_pointer_enter({
                        let field = field.clone();
                        let pointing = pointing.clone();
                        move |_| pointing.on_enter.call(field.id)
                    })
                    .on_pointer_leave({
                        let pointing = pointing.clone();
                        move |_| pointing.on_leave.call(())
                    })
                    .on_focus({
                        let field = field.clone();
                        let pointing = pointing.clone();
                        move |_| pointing.on_enter.call(field.id)
                    })
                    .on_blur(move |_| pointing.on_leave.call(()))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(field.label),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_h_5().truncate().text_size(px(13.0)))
                                    .map(|parent| {
                                        if is_reading {
                                            return parent.child(
                                                div().look(
                                                    Look::new()
                                                        .bg(theme().foreground.opacity(0.1))
                                                        .h_3()
                                                        .w_24()
                                                        .animate(Animation::Pulse)
                                                        .rounded_full(),
                                                ),
                                            );
                                        }
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .transition(
                                                            Moves::OPACITY,
                                                            300,
                                                            Curve::Default,
                                                        )
                                                        .starting(|look| look.opacity(0.0)),
                                                )
                                                .child(value),
                                        )
                                    }),
                            ),
                    )
                    .child(meter_of(status, percent)),
            )
            .carried(presence)
    }
}

struct ReviewCard {
    key: Key,
    field: ExtractedField,
    position: usize,
    total: usize,
    on_confirm: EventHandler<&'static str>,
    on_edit: EventHandler<(&'static str, String)>,
}

component!(ReviewCard);

impl ReviewCard {
    #[track_caller]
    pub fn new(field: ExtractedField) -> Self {
        Self {
            key: Key::here(),
            field,
            position: 0,
            total: 0,
            on_confirm: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(&'static str) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for ReviewCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            position,
            total,
            on_confirm,
            on_edit,
            ..
        } = self;

        let is_editing = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, || field.value.to_string());
        let percent = percent_of(field.confidence);
        let current_draft = draft();
        let trimmed = current_draft.trim();
        let cannot_save = trimmed.is_empty();
        let field_name = field.label.to_lowercase();
        let input_id = format!("edit-{}", field.id);
        let label_for = input_id.clone();
        let save = {
            let draft = draft.clone();
            let field = field.clone();
            move || {
                let text = draft.peek().trim().to_string();
                if text.is_empty() {
                    return;
                }
                on_edit.call((field.id, text));
            }
        };
        let cancel_edit = {
            let draft = draft.clone();
            let field = field.clone();
            let is_editing = is_editing.clone();
            move || {
                let editing = is_editing;
                editing.set(false);
                let text = draft;
                text.set(field.value.to_string());
            }
        };
        let handle_keys = {
            let cancel_edit = cancel_edit.clone();
            let save = save.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    prevent_default();
                    save();
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    cancel_edit();
                }
            }
        };
        let focus_on_mount = move |event: FocusHandle| {
            spawn(async move {
                control::focus(&event);
            });
        };
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3p5(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        TriangleAlertIcon::new().look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("Check the {field_name}")),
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
                            .child(format!("{position} of {total}")),
                    ),
            )
            .child(AnimatedSize::new().map(|parent| {
                if is_editing() {
                    return parent.child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .r#for(label_for)
                                    .child(field.label),
                            )
                            .child(
                                Input::new()
                                    .id(input_id)
                                    .value(current_draft.clone())
                                    .on_value_change(move |text: String| draft.set(text))
                                    .on_key_down(handle_keys)
                                    .on_mounted(focus_on_mount),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .child(
                            div()
                                .look(Look::new().flex().items_baseline().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_base()
                                                .line_height(rems(1.5))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                        .child(field.value),
                                )
                                .child(
                                    Badge::new()
                                        .look(Look::new().tabular())
                                        .variant(BadgeVariant::Warning)
                                        .child(format!("{percent}% sure")),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .children(field.reason),
                        ),
                )
            }))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .map(|parent| {
                        if is_editing() {
                            return parent
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .disabled(cannot_save)
                                        .on_click(move |_| save())
                                        .child(format!("Save the {field_name}")),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(move |_| cancel_edit())
                                        .child("Cancel"),
                                );
                        }
                        parent
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_confirm.call(field.id))
                                    .child(CheckIcon::new())
                                    .child("Confirm"),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| is_editing.set(true))
                                    .child(PencilIcon::new())
                                    .child("Edit"),
                            )
                    }),
            )
    }
}

struct ReviewSlot {
    key: Key,
    field: ExtractedField,
    position: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_confirm: EventHandler<&'static str>,
    on_edit: EventHandler<(&'static str, String)>,
}

component!(ReviewSlot);

impl ReviewSlot {
    #[track_caller]
    pub fn new(field: ExtractedField, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            field,
            position: 0,
            presence,
            motion,
            on_confirm: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(&'static str) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for ReviewSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            position,
            presence,
            motion,
            on_confirm,
            on_edit,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let total = low_fields().len();
        div()
            .look(presence.look())
            .child(
                ReviewCard::new(field)
                    .position(position)
                    .total(total)
                    .on_confirm(move |event| on_confirm.call(event))
                    .on_edit(move |event| on_edit.call(event)),
            )
            .carried(presence)
    }
}

fn save_labels() -> MorphLabels {
    MorphLabels {
        idle: "Accept all".to_string(),
        busy: "Saving".to_string(),
        done: "Saved".to_string(),
    }
}

fn accept_line_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved to Payables";
    }
    "Every unsure field is checked"
}

struct AcceptSlot {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    save_state: MorphState,
    on_accept: EventHandler<ClickEvent>,
    on_replay: EventHandler<()>,
}

component!(AcceptSlot);

impl AcceptSlot {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, save_state: MorphState) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            save_state,
            on_accept: Callback::new(|_| {}),
            on_replay: Callback::new(|_| {}),
        }
    }

    pub fn on_accept(mut self, on_accept: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_accept = Callback::new(on_accept);
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }
}

impl RenderOnce for AcceptSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            save_state,
            on_accept,
            on_replay,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_saved = save_state == MorphState::Done;
        let line = accept_line_of(is_saved);
        div()
            .look(cn([
                Look::new().flex().flex_wrap().items_center().gap_2(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(line),
            )
            .child(
                ReplayButton::new()
                    .is_shown(is_saved)
                    .on_replay(move |event| on_replay.call(event))
                    .label("Read again"),
            )
            .child(
                MorphButton::new()
                    .r#type("button")
                    .size(ButtonSize::Sm)
                    .state(save_state)
                    .labels(save_labels())
                    .on_click(move |event| on_accept.call(event)),
            )
            .carried(presence)
    }
}

const FIELDS: &[ExtractedField] = &[
    ExtractedField {
        id: "supplier",
        label: "Supplier",
        key: "supplier",
        value: "Brightmoor Supply Ltd",
        confidence: 0.98,
        reason: None,
    },
    ExtractedField {
        id: "number",
        label: "Invoice number",
        key: "invoiceNumber",
        value: "INV-2026-0417",
        confidence: 0.99,
        reason: None,
    },
    ExtractedField {
        id: "issued",
        label: "Issue date",
        key: "issueDate",
        value: "3 Nov 2026",
        confidence: 0.97,
        reason: None,
    },
    ExtractedField {
        id: "due",
        label: "Due date",
        key: "dueDate",
        value: "19 Nov 2026",
        confidence: 0.62,
        reason: Some(
            "The date is written by hand. It reads 19, but the 9 could be a 4, which would make it 14 Nov.",
        ),
    },
    ExtractedField {
        id: "vat",
        label: "VAT number",
        key: "vatNumber",
        value: "GB 412 7781 06",
        confidence: 0.71,
        reason: Some(
            "A stamp covers part of the VAT number. Two digits were read through the ink.",
        ),
    },
    ExtractedField {
        id: "po",
        label: "Purchase order",
        key: "purchaseOrder",
        value: "PO-88213",
        confidence: 0.93,
        reason: None,
    },
    ExtractedField {
        id: "total",
        label: "Total",
        key: "totalEur",
        value: "1,104.00 EUR",
        confidence: 0.99,
        reason: None,
    },
    ExtractedField {
        id: "iban",
        label: "IBAN",
        key: "iban",
        value: "GB29 BRMS 6016 1331 9268 19",
        confidence: 0.95,
        reason: None,
    },
];

const FIELD_READ_MS: u64 = 220;

const FIELD_GAP_MS: u64 = 120;

const SAVING_MS: u64 = 800;

fn step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn start_read(field: &ExtractedField) -> RunEvent {
    let call = ToolCall {
        id: field.id.to_string(),
        tool: "read_field".to_string(),
        label: field.label.to_string(),
        status: CallStatus::Running,
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn finish_read(field: &ExtractedField) -> RunEvent {
    let value = JsonValue::from(field.value);
    let confidence = JsonValue::from(field.confidence);
    let output = JsonValue::object([("value", value), ("confidence", confidence)]);
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        output: Some(output),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: field.id.to_string(),
        patch,
    }
}

fn script() -> Vec<RunScriptStep> {
    let mut steps = vec![step(500, RunEvent::RunStarted { title: None })];
    for field in FIELDS {
        steps.push(step(FIELD_GAP_MS, start_read(field)));
        steps.push(step(FIELD_READ_MS, finish_read(field)));
    }
    steps.push(step(0, RunEvent::RunFinished(RunOutcome::Done)));
    steps
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "extraction".to_string(),
        title: "INV-2026-0417".to_string(),
        ..RunSnapshot::default()
    }
}

fn low_fields() -> Vec<ExtractedField> {
    let low = FIELDS.iter().filter(|field| is_low(field));
    low.copied().collect()
}

fn call_of<'a>(run: &'a RunSnapshot, field_id: &str) -> Option<&'a ToolCall> {
    run.calls.iter().find(|call| call.id == field_id)
}

fn read_fields_of(run: &RunSnapshot) -> Vec<ExtractedField> {
    let read = FIELDS
        .iter()
        .filter(|field| call_of(run, field.id).is_some());
    read.copied().collect()
}

fn value_of(field: &ExtractedField, edits: &HashMap<&'static str, String>) -> String {
    let edited = edits.get(field.id).cloned();
    edited.unwrap_or_else(|| field.value.to_string())
}

fn record_of(run: &RunSnapshot, edits: &HashMap<&'static str, String>) -> JsonValue {
    let mut members = Vec::new();
    for field in FIELDS {
        let call = call_of(run, field.id);
        if !has_output(call) {
            continue;
        }
        let value = value_of(field, edits);
        members.push((field.key, JsonValue::from(value)));
    }
    JsonValue::object(members)
}

fn progress_words_of(read: usize, total: usize) -> Vec<WordRollWord> {
    let value = read as f64;
    let count_word = WordRollWord::node(
        "read",
        read.to_string(),
        MotionNumber::new().value(value).into_any_element(),
    );
    if read == total {
        return vec!["All".into(), count_word, "fields".into(), "read".into()];
    }
    vec![
        count_word,
        "of".into(),
        total.to_string().into(),
        "fields".into(),
        "read".into(),
    ]
}

fn field_status_of(
    run: &RunSnapshot,
    checks: &HashMap<&'static str, FieldCheck>,
    field: &ExtractedField,
) -> FieldStatus {
    let is_read = has_output(call_of(run, field.id));
    let check = checks.get(field.id).copied();
    status_of(field, is_read, check)
}

fn unchecked_of(checks: &HashMap<&'static str, FieldCheck>) -> Vec<ExtractedField> {
    let low = low_fields();
    let left = low
        .into_iter()
        .filter(|field| !checks.contains_key(field.id));
    left.collect()
}

fn first_review_of(unchecked: &[ExtractedField], is_all_read: bool) -> Option<ExtractedField> {
    if !is_all_read {
        return None;
    }
    unchecked.first().copied()
}

fn active_id_of(
    hovered_id: Option<&'static str>,
    reviewing: Option<ExtractedField>,
    is_fields_tab: bool,
) -> Option<&'static str> {
    if !is_fields_tab {
        return None;
    }
    if hovered_id.is_some() {
        return hovered_id;
    }
    reviewing.map(|field| field.id)
}

fn tab_from(value: &str) -> Tab {
    if value == "json" {
        return Tab::Json;
    }
    Tab::Fields
}

fn tab_value_of(tab: Tab) -> &'static str {
    match tab {
        Tab::Fields => "fields",
        Tab::Json => "json",
    }
}

fn label_of(field_id: &str) -> &'static str {
    let field = FIELDS.iter().find(|candidate| candidate.id == field_id);
    let label = field.map(|found| found.label);
    label.unwrap_or("Field")
}

fn slots_of(reviewing: Option<ExtractedField>, position: usize, is_reviewed: bool) -> Vec<Slot> {
    let mut slots = Vec::new();
    if let Some(field) = reviewing {
        slots.push(Slot::Review { field, position });
    }
    if is_reviewed {
        slots.push(Slot::Accept);
    }
    slots
}

fn slot_key_of(slot: &Slot) -> &'static str {
    match slot {
        Slot::Review { field, .. } => field.id,
        Slot::Accept => "accept",
    }
}

pub struct Review09 {
    key: Key,
}

component!(Review09);
ndekoui_gpui::default_new!(Review09);

#[allow(dead_code)]
impl Review09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let checks = use_signal(window, cx, HashMap::<&'static str, FieldCheck>::new);
        let edits = use_signal(window, cx, HashMap::<&'static str, String>::new);
        let hovered_id = use_signal(window, cx, || None::<&'static str>);
        let thread = use_signal(window, cx, || None::<Thread>);
        let tab = use_signal(window, cx, || Tab::Fields);
        let save_state = use_signal(window, cx, || MorphState::Idle);
        let notice = use_signal(window, cx, String::new);
        let field_nodes: NodeMap = use_hook(window, cx, || CopyValue::new(HashMap::new()));
        let region_nodes: NodeMap = use_hook(window, cx, || CopyValue::new(HashMap::new()));
        let root = use_signal(window, cx, || None::<FocusHandle>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let rise = rise_presence_of(should_reduce_motion());
        let timeouts = use_timeouts(window, cx);
        let demo = use_demo_run(window, cx, script(), DemoRunOptions::new(initial_run()));
        let kept = use_kept_height(window, cx);
        let root_size = use_container_width(window, cx, 0.0);
        let snapshot = demo.snapshot.clone();
        let restart = demo.restart.clone();
        let read_fields = read_fields_of(&snapshot);
        let is_all_read = snapshot.status == RunStatus::Done;
        let current_checks = checks();
        let current_edits = edits();
        let unchecked = unchecked_of(&current_checks);
        let reviewing = first_review_of(&unchecked, is_all_read);
        let checked_count = low_fields().len() - unchecked.len();
        let none_left = unchecked.is_empty();
        let is_reviewed = is_all_read && none_left;
        let is_fields_tab = tab() == Tab::Fields;
        let active_id = active_id_of(hovered_id(), reviewing, is_fields_tab);
        let current_thread = thread();
        let shown_thread = thread_for(current_thread.as_ref(), active_id);
        let record = record_of(&snapshot, &current_edits);
        let total = FIELDS.len();
        let progress = progress_words_of(read_fields.len(), total);
        let tab_value = tab_value_of(tab());
        use_reactive_effect(window, cx, (active_id,), {
            let field_nodes = field_nodes.clone();
            let region_nodes = region_nodes.clone();
            let root = root.clone();
            let root_size = root_size.clone();
            move |(active_id,)| {
                let _ = root_size.width();
                let Some(field_id) = active_id else {
                    return;
                };
                let origin = root.peek().clone();
                let field = field_nodes.peek().get(field_id).cloned();
                let region = region_nodes.peek().get(field_id).cloned();
                spawn(measure(field_id, origin, field, region, thread));
            }
        });
        let enter = use_callback(window, cx, {
            let hovered_id = hovered_id.clone();
            move |id: &'static str| hovered_id.set(Some(id))
        });
        let leave = use_callback(window, cx, {
            let hovered_id = hovered_id.clone();
            move |()| hovered_id.set(None)
        });
        let confirm = {
            let checks = checks.clone();
            let notice = notice.clone();
            move |field_id: &'static str| {
                checks.write().insert(field_id, FieldCheck::Confirmed);
                let label = label_of(field_id);
                notice.set(format!("{label} confirmed"));
            }
        };
        let edit = {
            let checks = checks.clone();
            let edits = edits.clone();
            let notice = notice.clone();
            move |(field_id, value): (&'static str, String)| {
                let label = label_of(field_id);
                notice.set(format!("{label} changed to {value}"));
                edits.write().insert(field_id, value);
                checks.write().insert(field_id, FieldCheck::Edited);
            }
        };
        let accept_all = {
            let is_reviewed = is_reviewed.clone();
            let notice = notice.clone();
            let save_state = save_state.clone();
            let timeouts = timeouts.clone();
            move |_: ClickEvent| {
                if !is_reviewed {
                    return;
                }
                save_state.set(MorphState::Busy);
                let finish = {
                    let notice = notice.clone();
                    let save_state = save_state.clone();
                    let total = total.clone();
                    move || {
                        save_state.set(MorphState::Done);
                        let fields = count_of(total, "field", None);
                        notice.set(format!("Saved {fields} to Payables"));
                    }
                };
                timeouts.schedule(finish, SAVING_MS);
            }
        };
        let replay = {
            let notice = notice.clone();
            let save_state = save_state.clone();
            move |()| {
                timeouts.clear_all();
                checks.set(HashMap::new());
                edits.set(HashMap::new());
                hovered_id.set(None);
                save_state.set(MorphState::Idle);
                notice.set(String::new());
                restart.call(());
            }
        };
        let regions = Pointing {
            active_id,
            nodes: region_nodes,
            on_enter: enter,
            on_leave: leave,
        };
        let field_pointing = Pointing {
            nodes: field_nodes,
            ..regions.clone()
        };
        let field_list = use_presence_list(
            window,
            cx,
            &read_fields,
            |field: &ExtractedField| field.id,
            PresenceMode::Sync,
        );
        let field_rows = field_list.rows();
        let slots = slots_of(reviewing, checked_count + 1, is_reviewed);
        let slot_list = use_presence_list(window, cx, &slots, slot_key_of, PresenceMode::PopLayout);
        let slot_rows = slot_list.rows();
        let state = save_state();
        html::tag()
            .look(cn([
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .relative()
                    .w_full()
                    .max_w(rems(52.0))
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_mounted(move |event: FocusHandle| {
                root.set(Some(event));
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(1)
                            .gap_4()
                            .at_container(px(576.0), |look| {
                                look.grid_columns(&[Track::Fr(1.05), Track::Fr(1.0)])
                            }),
                    )
                    .child(Invoice::new(regions))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .child(
                                Tabs::new()
                                    .look(Look::new().gap_3())
                                    .value(tab_value)
                                    .on_value_change(move |value: String| tab.set(tab_from(&value)))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_2(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(WordRoll::new().words(progress)),
                                            )
                                            .child(
                                                TabsList::new()
                                                    .variant(TabsListVariant::Segmented)
                                                    .child(
                                                        TabsTab::new()
                                                            .value("fields")
                                                            .child("Fields"),
                                                    )
                                                    .child(
                                                        TabsTab::new().value("json").child("JSON"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        TabsPanel::new().value("fields").child(
                                            div()
                                                .look(Look::new().flex().flex_col())
                                                .role(Role::List)
                                                .aria_label("Extracted fields")
                                                .children(field_rows.into_iter().map(|row| {
                                                    FieldItem::new(
                                                        row.item,
                                                        field_status_of(
                                                            &snapshot,
                                                            &current_checks,
                                                            &row.item,
                                                        ),
                                                        row.presence,
                                                        field_pointing.clone(),
                                                    )
                                                    .key(row.key)
                                                    .value(value_of(&row.item, &current_edits))
                                                })),
                                        ),
                                    )
                                    .child(
                                        TabsPanel::new().value("json").child(
                                            JsonView::new()
                                                .look(Look::new().max_h_80().overflow_y_scroll())
                                                .value(record),
                                        ),
                                    ),
                            )
                            .child(AnimatedSize::new().children(slot_rows.into_iter().map(
                                |row| {
                                    match row.item {
                                        Slot::Review { field, position } => {
                                            ReviewSlot::new(field, row.presence, rise)
                                                .key(row.key)
                                                .position(position)
                                                .on_confirm(confirm)
                                                .on_edit(edit)
                                                .into_any_element()
                                        }
                                        Slot::Accept => AcceptSlot::new(row.presence, rise, state)
                                            .key(row.key)
                                            .on_accept(accept_all)
                                            .on_replay(replay.clone())
                                            .into_any_element(),
                                    }
                                },
                            ))),
                    ),
            )
            .child(
                ThreadLayer::new().when_some(shown_thread, |parent, thread| parent.thread(thread)),
            )
            .child(LiveRegion::new().message(notice()))
            .child(demo.probe())
            .child(kept.probe())
            .child(root_size.probe())
    }
}
