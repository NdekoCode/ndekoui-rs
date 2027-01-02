use gpui::{BoxShadow, FontWeight, Role, black};
use ndekoui_gpui::icons::{
    ChevronDownIcon, CircleCheckIcon, CircleDashedIcon, CircleXIcon, LoaderIcon,
};
use ndekoui_gpui::json::{JsonObject, JsonValue, entries_of, format_value};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::{MONO, theme};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

fn root() -> Look {
    let fall = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[fall])
}

fn trigger() -> Look {
    let wash = theme().foreground.opacity(0.025);
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .flex()
        .h_10()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .px_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(wash))
        .focus_visible(move |look| look.ring(px(3.0), halo).ring_inset())
}

fn chevron(is_open: bool) -> Look {
    let look = Look::new()
        .ml_auto()
        .size_4()
        .flex_shrink_0()
        .text_color(theme().muted_foreground)
        .transition(Moves::MOVE, 200, Curve::OutStrong);
    if is_open {
        return look.rotate(180.0);
    }
    look.rotate(0.0)
}

fn value_box() -> Look {
    let night = theme().foreground.opacity(0.05);
    Look::new()
        .rounded(theme().radius_lg)
        .bg(theme().foreground.opacity(0.03))
        .p(px(10.0))
        .font_family(MONO)
        .text_size(px(12.0))
        .line_height(relative(1.625))
        .dark(move |look| look.bg(night))
}

fn note() -> gpui::Div {
    div()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme().muted_foreground)
}

fn section_label() -> gpui::Div {
    note().mb(px(6.0)).font_weight(FontWeight::MEDIUM)
}

#[allow(dead_code, reason = "an app uses only some of the states")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolState {
    #[default]
    InputStreaming,
    InputAvailable,
    OutputAvailable,
    OutputError,
}

impl ToolState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InputStreaming => "input-streaming",
            Self::InputAvailable => "input-available",
            Self::OutputAvailable => "output-available",
            Self::OutputError => "output-error",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::InputStreaming => "Preparing",
            Self::InputAvailable => "Running",
            Self::OutputAvailable => "Done",
            Self::OutputError => "Failed",
        }
    }

    fn badge(self) -> BadgeVariant {
        match self {
            Self::InputStreaming => BadgeVariant::Secondary,
            Self::InputAvailable => BadgeVariant::Info,
            Self::OutputAvailable => BadgeVariant::Success,
            Self::OutputError => BadgeVariant::Destructive,
        }
    }

    fn icon(self) -> AnyElement {
        let look = Look::new().size_4();
        match self {
            Self::InputStreaming => CircleDashedIcon::new()
                .look(look.text_color(theme().muted_foreground))
                .into_any_element(),
            Self::InputAvailable => LoaderIcon::new()
                .look(
                    look.text_color(theme().info_foreground)
                        .animate(Animation::Spin),
                )
                .into_any_element(),
            Self::OutputAvailable => CircleCheckIcon::new()
                .look(look.text_color(theme().success_foreground))
                .into_any_element(),
            Self::OutputError => CircleXIcon::new()
                .look(look.text_color(theme().destructive_ink))
                .into_any_element(),
        }
    }

    fn waiting_note(self) -> Option<&'static str> {
        match self {
            Self::InputStreaming => Some("Preparing the call"),
            Self::InputAvailable => Some("Waiting for the result"),
            Self::OutputAvailable | Self::OutputError => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolPart {
    pub r#type: String,
    pub state: ToolState,
    pub input: Option<JsonObject>,
    pub output: Option<JsonObject>,
    pub tool_call_id: Option<String>,
    pub error_text: Option<String>,
}

fn filled_record_of(record: Option<JsonObject>) -> Option<JsonObject> {
    record.filter(|record| !record.is_empty())
}

fn filled_text_of(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.is_empty())
}

fn visible_error_of(state: ToolState, error_text: Option<String>) -> Option<String> {
    let is_failed = state == ToolState::OutputError;
    if !is_failed {
        return None;
    }
    filled_text_of(error_text)
}

fn input_line_of(key: &str, value: &JsonValue) -> gpui::Div {
    let name = div()
        .flex_shrink_0()
        .text_color(theme().muted_foreground)
        .child(format!("{key}:"));
    let value_text = format_value(Some(value));
    let value = div().flex_1().min_w_0().child(value_text);
    div().flex().gap(px(6.0)).child(name).child(value)
}

fn tool_input_of(input: JsonObject) -> gpui::Div {
    let entries = entries_of(&input);
    let lines: Vec<gpui::Div> = entries
        .into_iter()
        .map(|(key, value)| input_line_of(key, value))
        .collect();
    let stack = Look::new().flex().flex_col().gap_1();
    div()
        .child(section_label().child("Input"))
        .child(div().look(cn([value_box(), stack])).children(lines))
}

fn tool_output_of(output: JsonObject) -> gpui::Div {
    let value = JsonValue::Object(output);
    let text = format_value(Some(&value));
    let output = div()
        .id("output")
        .overflow_y_scroll()
        .look(cn([value_box(), Look::new().max_h(px(240.0))]))
        .child(text);
    div().child(section_label().child("Output")).child(output)
}

fn tool_error_of(error_text: String) -> gpui::Div {
    let error = div()
        .rounded(theme().radius_lg)
        .bg(theme().destructive.opacity(0.1))
        .p(px(10.0))
        .text_size(px(12.0))
        .line_height(relative(1.625))
        .text_color(theme().destructive_ink)
        .child(error_text);
    div().child(section_label().child("Error")).child(error)
}

pub struct Tool {
    key: Key,
    tool_part: ToolPart,
    default_open: bool,
    open: Option<bool>,
    on_open_change: Option<Callback<bool>>,
    look: Look,
}

component!(Tool);
ndekoui_gpui::default_new!(Tool);

impl Tool {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tool_part: ToolPart::default(),
            default_open: false,
            open: None,
            on_open_change: None,
            look: Look::new(),
        }
    }

    pub fn tool_part(mut self, tool_part: ToolPart) -> Self {
        self.tool_part = tool_part;
        self
    }

    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    pub fn open(mut self, open: impl Into<Option<bool>>) -> Self {
        self.open = open.into();
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Callback::new(on_open_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Tool {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let internal_open = use_signal(window, cx, || default_open);
        let is_controlled = self.open.is_some();
        let is_open = self.open.unwrap_or(internal_open.get());
        let on_open_change = self.on_open_change;
        let ToolPart {
            r#type,
            state,
            input,
            output,
            tool_call_id,
            error_text,
        } = self.tool_part;
        let state_name = state.as_str();
        let toggle = move |_: &gpui::ClickEvent, _: &mut Window, _: &mut App| {
            let next_open = !is_open;
            if !is_controlled {
                internal_open.set(next_open);
            }
            if let Some(on_open_change) = &on_open_change {
                on_open_change.call(next_open);
            }
        };
        let icon = Swap::new()
            .swap_key(state_name)
            .look(Look::new().size_4().flex_shrink_0())
            .content(move || state.icon());
        let name = div()
            .min_w_0()
            .truncate()
            .font_family(MONO)
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(FontWeight::MEDIUM)
            .child(r#type);
        let badge = move || Badge::new().variant(state.badge()).child(state.label());
        let trigger = div()
            .id("trigger")
            .role(Role::Button)
            .tab_index(0)
            .aria_expanded(is_open)
            .on_click(toggle)
            .look(trigger())
            .child(icon)
            .child(name)
            .child(Swap::new().swap_key(state_name).content(badge))
            .child(ChevronDownIcon::new().look(chevron(is_open)));
        let input_section = filled_record_of(input).map(tool_input_of);
        let output_section = output.map(tool_output_of);
        let error_section = visible_error_of(state, error_text).map(tool_error_of);
        let waiting = state.waiting_note().map(|text| note().child(text));
        let call = filled_text_of(tool_call_id)
            .map(|id| note().font_family(MONO).child(format!("Call {id}")));
        let details = div()
            .flex()
            .flex_col()
            .gap_3()
            .px_3()
            .pt_1()
            .pb_3()
            .children(input_section)
            .children(output_section)
            .children(error_section)
            .children(waiting)
            .children(call);
        div()
            .look(cn([root(), self.look]))
            .child(trigger)
            .child(Fold::new().open(is_open).child(details))
    }
}
