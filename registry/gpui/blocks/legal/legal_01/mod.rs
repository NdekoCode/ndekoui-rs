pub mod data;
pub mod legal_model;
pub mod section_index;

use gpui::{HighlightStyle, Role, StyledText};
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_gpui::{Orientation, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use self::data::{ContentBlock, DOCUMENTS, PAGE};
use self::legal_model::{document_id_of, document_of, reading_time_of, section_dom_id_of};
use self::section_index::{SectionIndex, current_section_of};

const ARTICLE_ID: &str = "legal-01-document";

fn tab_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .relative()
        .z(10)
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("active", |look| look.text_color(theme().foreground))
}

fn indicator_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .using(|look, vars| {
            look.h(vars.px("active-tab-height"))
                .w_full()
                .translate_y(vars.px("active-tab-top"))
        })
        .rounded(theme().radius_md)
        .transition(Moves::MOVE | Moves::SIZE, 300, Curve::OutStrong)
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn contact_link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const CROSSFADE_TRANSITION: Transition =
    Transition::tween(0.22, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const CROSSFADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

fn crossfade_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CROSSFADE_VARIANTS
}

fn tab_id_of(document_id: &str) -> String {
    format!("legal-01-tab-{document_id}")
}

fn document_labels() -> Vec<ItemLabel> {
    let labels = DOCUMENTS
        .iter()
        .map(|legal_document| ItemLabel::new(legal_document.id.to_string(), legal_document.title));
    labels.collect()
}

/// A document opened from further down is read from its start.
fn bring_article_into_view() {
    let reading = page::reading_of(ARTICLE_ID);
    let is_above = reading.is_some_and(|(starts, scroll_top, _)| starts[0] < scroll_top);
    if is_above {
        page::start_on(ARTICLE_ID, 32.0, false);
    }
}

fn bullet_look() -> Look {
    Look::new()
        .absolute()
        .left(px(-17.0))
        .using(|look, vars| look.top(vars.lh(0.5) - px(2.5)))
        .size(px(5.0))
        .rounded_full()
        .bg(theme().muted_foreground)
}

/// A line of a list, with its bullet in the margin.
fn list_line_of(text: impl IntoElement) -> impl IntoElement {
    div()
        .look(Look::new().relative())
        .child(div().look(bullet_look()))
        .child(text)
}

fn term_line_of(term: &str, text: &str) -> StyledText {
    let line = format!("{term}: {text}");
    let strong = HighlightStyle {
        color: Some(theme().foreground),
        font_weight: Some(FontWeight::MEDIUM),
        ..HighlightStyle::default()
    };
    let name = 0..term.len() + 1;
    StyledText::new(line).with_highlights([(name, strong)])
}

fn block_of(block: &'static ContentBlock) -> AnyElement {
    match block {
        ContentBlock::Paragraph(text) => div().child(*text).into_any_element(),
        ContentBlock::List(items) => div()
            .look(Look::new().flex().flex_col().gap_2().pl_5())
            .role(Role::List)
            .children(
                items
                    .iter()
                    .map(|item| list_line_of(term_line_of(item.term, item.text))),
            )
            .into_any_element(),
    }
}

struct DocumentBody {
    key: Key,
    document_id: &'static str,
}

component!(DocumentBody);

impl DocumentBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            document_id: "",
        }
    }

    pub fn document_id(mut self, document_id: &'static str) -> Self {
        self.document_id = document_id;
        self
    }
}

impl RenderOnce for DocumentBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { document_id, .. } = self;

        let legal_document = document_of(document_id);
        let reading_time = reading_time_of(legal_document);
        let contact_href = format!("mailto:{}", PAGE.contact);
        div()
            .look(Look::new().flex().flex_col().gap_8())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(legal_document.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!(
                                "Effective {} · {reading_time}",
                                legal_document.effective
                            )),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.025))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_xl)
                            .p_4(),
                    )
                    .role(Role::Region)
                    .aria_label("In short")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_ink)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("In short"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .pl_5()
                                    .text_size(px(13.0))
                                    .line_height(relative(1.625)),
                            )
                            .role(Role::List)
                            .children(
                                legal_document
                                    .summary
                                    .iter()
                                    .map(|line| list_line_of(*line)),
                            ),
                    ),
            )
            .children(legal_document.sections.iter().map(|legal_section| {
                div()
                    .id(legal_section.id)
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .id(section_dom_id_of(document_id, legal_section.id))
                            .tabindex(-1)
                            .child(legal_section.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_3()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .text_sm()
                                    .line_height(relative(1.625)),
                            )
                            .children(legal_section.blocks.iter().map(|block| block_of(block))),
                    )
            }))
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child("Questions about this document go to ")
                    .child(
                        html::anchor()
                            .look(contact_link_look())
                            .href(contact_href)
                            .child(PAGE.contact),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    document_id: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            document_id: "",
            presence,
            motion,
        }
    }

    pub fn document_id(mut self, document_id: &'static str) -> Self {
        self.document_id = document_id;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            document_id,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(DocumentBody::new().document_id(document_id))
            .carried(presence)
    }
}

pub struct Legal01 {
    key: Key,
}

component!(Legal01);
ndekoui_gpui::default_new!(Legal01);

#[allow(dead_code)]
impl Legal01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Legal01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let document_id = use_signal(window, cx, || DOCUMENTS[0].id);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let crossfade_variants = crossfade_variants_of(should_reduce_motion());
        let current_id = document_id();
        let article = use_box(window, cx);
        let current_section_id = current_section_of(current_id);
        let swap = use_swap(window, cx, &current_id, |id: &&'static str| *id);
        let swap_rows = swap.rows();
        let open_document = move |value: String| {
            let Some(id) = document_id_of(&value) else {
                return;
            };
            document_id.set(id);
            bring_article_into_view();
        };
        let pick_option = {
            let open_document = open_document.clone();
            move |value: Option<String>| {
                let Some(value) = value else {
                    return;
                };
                open_document(value);
            }
        };
        let items = document_labels();
        let option_value = Some(current_id.to_string());
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .w_full()
                            .max_w(rems(72.0))
                            .px_4()
                            .py_12()
                            .sm(|look| look.px_6())
                            .lg(|look| look.px_8().py_16()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(PAGE.eyebrow),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(PAGE.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(PAGE.description),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(PAGE.notice),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_10()
                                    .grid()
                                    .gap_8()
                                    .lg(|look| {
                                        look.grid_columns(&[Track::Rem(11.0), Track::Fr(1.0)])
                                            .gap_12()
                                    })
                                    .xl(|look| {
                                        look.grid_columns(&[
                                            Track::Rem(11.0),
                                            Track::Fr(1.0),
                                            Track::Rem(11.0),
                                        ])
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().lg(|look| look.sticky().top_8().self_start()))
                                    .child(
                                        div().look(Look::new().lg(|look| look.hidden())).child(
                                            Select::new()
                                                .items(items)
                                                .value(option_value)
                                                .on_value_change(pick_option)
                                                .child(
                                                    SelectTrigger::new()
                                                        .look(Look::new().w_full())
                                                        .aria_label("Document")
                                                        .child(SelectValue::new()),
                                                )
                                                .child(SelectContent::new().children(
                                                    DOCUMENTS.iter().map(|legal_document| {
                                                        SelectItem::new()
                                                            .key(legal_document.id)
                                                            .value(legal_document.id)
                                                            .child(legal_document.title)
                                                    }),
                                                )),
                                        ),
                                    )
                                    .child(
                                        TabsPrimitive::new()
                                            .look(Look::new().hidden().lg(|look| look.block()))
                                            .value(current_id)
                                            .on_value_change(open_document)
                                            .orientation(Orientation::Vertical)
                                            .child(
                                                TabsListPrimitive::new()
                                                    .look(
                                                        Look::new()
                                                            .relative()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_0p5(),
                                                    )
                                                    .aria_label("Documents")
                                                    .children(DOCUMENTS.iter().map(
                                                        |legal_document| {
                                                            TabsTabPrimitive::new()
                                                                .key(legal_document.id)
                                                                .look(tab_look())
                                                                .value(legal_document.id)
                                                                .id(tab_id_of(legal_document.id))
                                                                .child(legal_document.title)
                                                        },
                                                    ))
                                                    .child(
                                                        TabsIndicatorPrimitive::new()
                                                            .look(indicator_look()),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id(ARTICLE_ID)
                                    .look(Look::new().relative().max_w(rems(42.0)).min_w_0())
                                    .role(Role::TabPanel)
                                    .child(
                                        AnimatedSize::new()
                                            .content_look(Look::new().relative())
                                            .children(swap_rows.into_iter().map(|row| {
                                                SwapRow::new(row.presence, crossfade_variants)
                                                    .key(row.key)
                                                    .document_id(row.item)
                                            })),
                                    )
                                    .child(page::name_place(ARTICLE_ID))
                                    .child(article.probe()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .xl(|look| look.sticky().top_8().block().self_start()),
                                    )
                                    .role(Role::Complementary)
                                    .child(
                                        SectionIndex::new()
                                            .key(current_id)
                                            .document_id(current_id)
                                            .current_id(current_section_id),
                                    ),
                            ),
                    ),
            )
    }
}
