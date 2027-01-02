use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use super::legal_model::{document_of, section_dom_id_of};

const ROW_HEIGHT_PX: f64 = 28.0;

const READING_LINE_PX: f64 = 120.0;

const TITLE_GAP_PX: f64 = 32.0;

fn link_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .items_center()
        .truncate()
        .rounded(theme().radius_sm)
        .pl_3p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn link_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("location");
    }
    None
}

#[track_caller]
/// The last section whose title went past the reading line, as the page was last drawn.
pub fn current_section_of(document_id: &str) -> &'static str {
    let sections = document_of(document_id).sections;
    let titles = sections.iter();
    let titles = titles.map(|section| section_dom_id_of(document_id, section.id));
    let titles: Vec<String> = titles.collect();
    let Some((starts, scroll_top, longest)) = page::reading_of(&titles.join(",")) else {
        return sections[0].id;
    };
    let is_at_bottom = scroll_top >= longest - 4.0;
    let is_passed = |start: &&f64| **start - scroll_top <= READING_LINE_PX;
    let passed = starts.iter().filter(is_passed).count();
    let read = match is_at_bottom {
        true => sections.len(),
        false => passed,
    };
    sections[read.saturating_sub(1)].id
}

struct SectionLink {
    key: Key,
    document_id: &'static str,
    section_id: &'static str,
    title: &'static str,
    is_current: bool,
}

component!(SectionLink);

impl SectionLink {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            document_id: "",
            section_id: "",
            title: "",
            is_current: false,
        }
    }

    pub fn document_id(mut self, document_id: &'static str) -> Self {
        self.document_id = document_id;
        self
    }

    pub fn section_id(mut self, section_id: &'static str) -> Self {
        self.section_id = section_id;
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = is_current;
        self
    }
}

impl RenderOnce for SectionLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            document_id,
            section_id,
            title,
            is_current,
            ..
        } = self;

        let dom_id = section_dom_id_of(document_id, section_id);
        let href = format!("#{dom_id}");
        let tone = link_tone_of(is_current);
        let look = cn([link_look(), tone]);
        let jump = move |_: ClickEvent| {
            prevent_default();
            page::start_on(&dom_id, TITLE_GAP_PX, true);
            page::focus_id(&dom_id);
        };
        div().child(
            html::anchor()
                .look(look)
                .href(href)
                .when_some(aria_current_of(is_current), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click(jump)
                .child(title),
        )
    }
}

pub struct SectionIndex {
    key: Key,
    document_id: &'static str,
    current_id: &'static str,
}

component!(SectionIndex);
ndekoui_gpui::default_new!(SectionIndex);

#[allow(dead_code)]
impl SectionIndex {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            document_id: "",
            current_id: "",
        }
    }

    pub fn document_id(mut self, document_id: &'static str) -> Self {
        self.document_id = document_id;
        self
    }

    pub fn current_id(mut self, current_id: &'static str) -> Self {
        self.current_id = current_id;
        self
    }
}

impl RenderOnce for SectionIndex {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            document_id,
            current_id,
            ..
        } = self;

        let sections = document_of(document_id).sections;
        let current_index = sections.iter().position(|section| section.id == current_id);
        let marker_index = current_index.unwrap_or_default();
        let marker_index = marker_index as f64;
        let marker_offset = marker_index * ROW_HEIGHT_PX;
        let marker_style = Look::new()
            .h(px(ROW_HEIGHT_PX as f32))
            .translate_y(px(marker_offset as f32));
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::Navigation)
            .aria_label("On this page")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("On this page"),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        div().look(
                            Look::new()
                                .hairline_l()
                                .border_color(theme().border)
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(cn([
                                marker_style,
                                Look::new()
                                    .absolute()
                                    .left_0()
                                    .top_0()
                                    .flex()
                                    .w_0p5()
                                    .py_1p5()
                                    .transition(Moves::MOVE, 300, Curve::OutStrong),
                            ]))
                            .child(
                                div().look(Look::new().bg(theme().primary).w_full().rounded_full()),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(sections.iter().map(|section| {
                                SectionLink::new()
                                    .key(section.id)
                                    .document_id(document_id)
                                    .section_id(section.id)
                                    .title(section.title)
                                    .is_current(section.id == current_id)
                            })),
                    ),
            )
    }
}
