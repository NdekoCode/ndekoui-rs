use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArrowRightIcon, ArrowUpIcon, BadgeCheckIcon, MessageIcon, OfficeBuildingIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::avatar::Avatar;

use super::mega_inks::{night_look, sheet_look};

#[derive(Clone, Copy, PartialEq, Eq)]
enum PillTone {
    Neutral,
    Open,
    Progress,
    Done,
}

impl PillTone {
    fn look(self) -> Look {
        match self {
            Self::Neutral => Look::new()
                .bg(theme().foreground.opacity(0.05))
                .text_color(theme().muted_foreground)
                .dark(|look| look.bg(theme().foreground.opacity(0.12))),
            Self::Open => Look::new()
                .bg(Hsla::from(rgb(0x774b00)).opacity(0.14))
                .text_color(Hsla::from(rgb(0x774b00)))
                .dark(|look| {
                    look.bg(Hsla::from(rgb(0xf7cb65)).opacity(0.14))
                        .text_color(Hsla::from(rgb(0xf7cb65)))
                }),
            Self::Progress => Look::new()
                .bg(Hsla::from(rgb(0x8a5700)).opacity(0.15))
                .text_color(Hsla::from(rgb(0x8a5700)))
                .dark(|look| {
                    look.bg(Hsla::from(rgb(0xe9b452)).opacity(0.15))
                        .text_color(Hsla::from(rgb(0xe9b452)))
                }),
            Self::Done => Look::new()
                .bg(Hsla::from(rgb(0x006f38)).opacity(0.12))
                .text_color(Hsla::from(rgb(0x006f38)))
                .dark(|look| {
                    look.bg(Hsla::from(rgb(0x47b777)).opacity(0.12))
                        .text_color(Hsla::from(rgb(0x47b777)))
                }),
        }
    }
}

fn pill_look() -> Look {
    Look::new()
        .flex()
        .h_5()
        .flex_shrink_0()
        .items_center()
        .rounded_full()
        .px_2()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
}

fn sheet_top_look() -> Look {
    Look::new().rounded_t(theme().radius_xl)
}

const VOTERS: [&str; 4] = ["Lena Fischer", "Marco Silva", "Aiko Tanaka", "Sam Okoro"];

#[derive(Clone)]
struct PlanItem {
    name: &'static str,
    status: &'static str,
    tone: PillTone,
}

const PLAN: [PlanItem; 3] = [
    PlanItem {
        name: "Night theme",
        status: "Shipped",
        tone: PillTone::Done,
    },
    PlanItem {
        name: "Guest access",
        status: "In progress",
        tone: PillTone::Progress,
    },
    PlanItem {
        name: "Print view",
        status: "Planned",
        tone: PillTone::Neutral,
    },
];

fn bubble_look() -> Look {
    Look::new()
        .absolute()
        .flex()
        .aspect_square()
        .items_center()
        .justify_center()
        .rounded_full()
        .font_weight(FontWeight::SEMIBOLD)
}

#[derive(Clone)]
struct Bubble {
    label: &'static str,
    look: fn() -> Look,
}

const BUBBLES: [Bubble; 3] = [
    Bubble {
        label: "Speed",
        look: || {
            Look::new()
                .top_10()
                .left_neg_7()
                .w_40()
                .bg(Hsla::from(rgb(0xcc243d)))
                .text_lg()
                .line_height(rems(1.75))
                .text_color(white())
        },
    },
    Bubble {
        label: "Invoices",
        look: || {
            Look::new()
                .top_0()
                .right_0()
                .w(rems(5.5))
                .bg(white().opacity(0.85))
                .text_sm()
                .line_height(rems(1.25))
                .text_color(Hsla::from(rgb(0x481420)))
        },
    },
    Bubble {
        label: "Search",
        look: || {
            Look::new()
                .top(rems(7.0))
                .right_neg_2()
                .w(rems(4.5))
                .bg(white().opacity(0.6))
                .text_size(px(13.0))
                .text_color(Hsla::from(rgb(0x481420)))
                .dark(|look| look.bg(white().opacity(0.75)))
        },
    },
];

const TOOLS: [BrandSlug; 6] = [
    BrandSlug::Figma,
    BrandSlug::GitHub,
    BrandSlug::Discord,
    BrandSlug::Linear,
    BrandSlug::Jira,
    BrandSlug::Notion,
];

fn chip_look() -> Look {
    Look::new()
        .mb_4()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
}

fn picture_height_look() -> Look {
    Look::new().h(rems(9.5))
}

#[derive(Clone)]
struct CodeField {
    name: &'static str,
    value: &'static str,
    end: &'static str,
}

const CODE_FIELDS: [CodeField; 3] = [
    CodeField {
        name: "\"name\": ",
        value: "\"Atlas\"",
        end: ",",
    },
    CodeField {
        name: "\"owner\": ",
        value: "\"Lena\"",
        end: ",",
    },
    CodeField {
        name: "\"state\": ",
        value: "\"active\"",
        end: "",
    },
];

struct Pill {
    key: Key,
    tone: PillTone,
    children: Vec<AnyElement>,
}

component!(Pill);

impl Pill {
    #[track_caller]
    pub fn new(tone: PillTone) -> Self {
        Self {
            key: Key::here(),
            tone,
            children: Vec::new(),
        }
    }
}

impl ParentElement for Pill {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Pill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tone, children, .. } = self;

        let own_pill_look = cn([pill_look(), tone.look()]);
        div().look(own_pill_look).children(children)
    }
}

pub fn request_picture() -> AnyElement {
    let own_sheet_look = cn([sheet_look(), sheet_top_look(), Look::new().p_3().pb_4()]);
    div()
        .look(own_sheet_look)
        .child(
            div()
                .look(Look::new().flex().gap_2p5())
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().primary.opacity(0.1))
                                .ring(theme().hairline, theme().primary.opacity(0.25))
                                .flex()
                                .size_9()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded(theme().radius_md),
                        )
                        .child(
                            ArrowUpIcon::new()
                                .look(Look::new().text_color(theme().primary).size_5())
                                .stroke_width(1.5),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().min_w_0())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Export to a table"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new().mt_2().flex().children_look(|look| {
                                        look.not_first(|look| look.ml_neg_1p5())
                                    }),
                                )
                                .children(VOTERS.into_iter().map(|voter| {
                                    Avatar::new()
                                        .key(voter)
                                        .look(Look::new().ring(px(2.0), theme().card).size_6())
                                        .seed(voter)
                                })),
                        ),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().primary.opacity(0.1))
                        .text_color(theme().primary_ink)
                        .mt_3()
                        .rounded(theme().radius_md)
                        .p_2()
                        .text_xs()
                        .line_height(rems(1.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child("Added this morning"),
        )
        .into_any_element()
}

pub fn plan_picture() -> AnyElement {
    let own_sheet_look = cn([sheet_look(), sheet_top_look(), Look::new().px_3().py_1p5()]);
    div()
        .look(own_sheet_look)
        .role(Role::List)
        .children(PLAN.into_iter().map(|item| {
            div()
                .id(item.name)
                .look(
                    Look::new()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .py_1p5()
                        .text_size(px(13.0))
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(item.name)
                .child(Pill::new(item.tone).child(item.status))
        }))
        .into_any_element()
}

pub fn bubble_picture() -> AnyElement {
    div()
        .look(Look::new().relative().h(rems(13.0)))
        .children(BUBBLES.into_iter().map(|bubble| {
            div()
                .id(bubble.label)
                .look(cn([bubble_look(), (bubble.look)()]))
                .child(bubble.label)
        }))
        .into_any_element()
}

pub fn tools_picture() -> AnyElement {
    div()
        .look(Look::new().mb_neg_5().grid().grid_cols(3).gap_2())
        .children(TOOLS.into_iter().enumerate().map(|(index, tool)| {
            div()
                .id(index)
                .look(
                    Look::new()
                        .flex()
                        .h_16()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg)
                        .bg(white()),
                )
                .child(
                    BrandLogo::new()
                        .look(Look::new().size_7().dark(|look| {
                            look.using(|look, vars| look.text_color(vars.color("brand")))
                        }))
                        .brand(tool),
                )
        }))
        .into_any_element()
}

pub fn team_chip() -> AnyElement {
    let own_chip_look = cn([sheet_look(), chip_look()]);
    div()
        .look(own_chip_look)
        .child(
            OfficeBuildingIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_4())
                .stroke_width(1.5),
        )
        .child("A travel agency")
        .child(
            BadgeCheckIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().primary_ink)
                        .ml_auto()
                        .size_4(),
                )
                .stroke_width(1.5),
        )
        .into_any_element()
}

pub fn topic_chip() -> AnyElement {
    let own_chip_look = cn([sheet_look(), chip_look()]);
    div()
        .look(own_chip_look)
        .child(
            ArrowUpIcon::new()
                .look(Look::new().text_color(theme().primary).size_4())
                .stroke_width(1.5),
        )
        .child("Keyboard shortcuts")
        .into_any_element()
}

pub fn status_chip() -> AnyElement {
    let own_chip_look = cn([sheet_look(), chip_look()]);
    div()
        .look(own_chip_look)
        .child(Pill::new(PillTone::Open).child("Draft"))
        .child(
            ArrowRightIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_3p5())
                .stroke_width(1.5),
        )
        .child(Pill::new(PillTone::Done).child("Published"))
        .into_any_element()
}

pub fn widget_picture() -> AnyElement {
    let own_sheet_look = cn([
        sheet_look(),
        sheet_top_look(),
        picture_height_look(),
        Look::new().p_3(),
    ]);
    div()
        .look(own_sheet_look)
        .child(
            div()
                .look(Look::new().flex().gap_1())
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.15))
                            .size_2()
                            .rounded_full(),
                    ),
                )
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.15))
                            .size_2()
                            .rounded_full(),
                    ),
                )
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.15))
                            .size_2()
                            .rounded_full(),
                    ),
                ),
        )
        .child(
            div()
                .look(Look::new().mt_5().flex().items_end().justify_end().gap_2())
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.06))
                                .rounded(theme().radius_lg)
                                .px_3()
                                .py_2()
                                .text_size(px(13.0))
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child("Need a hand?"),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().primary)
                                .text_color(theme().primary_foreground)
                                .flex()
                                .size_10()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded(theme().radius_xl),
                        )
                        .child(
                            MessageIcon::new()
                                .look(Look::new().size_5())
                                .stroke_width(1.5),
                        ),
                ),
        )
        .into_any_element()
}

pub fn code_picture() -> AnyElement {
    let code_look = cn([
        night_look(),
        picture_height_look(),
        Look::new()
            .rounded_t(theme().radius_xl)
            .p_3()
            .font_family(MONO)
            .text_xs()
            .line_height(rems(1.25)),
    ]);
    div()
        .look(code_look)
        .child(
            html::inline()
                .child(
                    div()
                        .look(Look::new().text_color(Hsla::from(rgb(0x6ed889))))
                        .child("GET"),
                )
                .child(" /v1/projects"),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .mt_2()
                        .using(|look, vars| look.text_color(vars.color("ink-muted"))),
                )
                .child("{"),
        )
        .children(CODE_FIELDS.into_iter().map(|field| {
            html::inline()
                .id(field.name)
                .look(
                    Look::new()
                        .pl_3()
                        .using(|look, vars| look.text_color(vars.color("ink-muted"))),
                )
                .child(field.name)
                .child(
                    div()
                        .look(Look::new().text_color(Hsla::from(rgb(0xfcbe54))))
                        .child(field.value),
                )
                .child(field.end)
        }))
        .into_any_element()
}

pub fn assistant_picture() -> AnyElement {
    let picture_look = cn([
        picture_height_look(),
        Look::new().text_size(px(13.0)).line_height(rems(1.25)),
    ]);
    let answer_look = cn([
        sheet_look(),
        Look::new()
            .mt_2p5()
            .flex()
            .gap_2p5()
            .rounded(theme().radius_xl)
            .p_3()
            .font_weight(FontWeight::MEDIUM),
    ]);
    div()
        .look(picture_look)
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.08))
                        .ml_auto()
                        .w_fit()
                        .rounded(theme().radius_xl)
                        .px_3()
                        .py_2(),
                )
                .child("What is due this week?"),
        )
        .child(
            div()
                .look(answer_look)
                .child(
                    BrandLogo::new()
                        .look(Look::new().mt_0p5().size_4())
                        .brand(BrandSlug::Claude),
                )
                .child("Two tasks. The first one is due on Tuesday."),
        )
        .into_any_element()
}
