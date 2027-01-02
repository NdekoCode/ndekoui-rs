pub mod data;
pub mod feedback_card;
pub mod session;

use gpui::Role;
use ndekoui_gpui::icons::{ChevronRightIcon, InfoIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{
    ARTICLE, ArticleBlock, ArticleSection, CONTACT, RELATED, RelatedArticle, SECTIONS, SITE,
};
use self::feedback_card::FeedbackCard;
use self::session::{Answer, FeedbackAction, LOOP_AFTER_MS, initial, reducer, resting, script};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn home_link_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

fn note_link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn related_link_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn step_number_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn follow_of(answer: Answer) -> &'static str {
    if answer == Answer::No {
        return "[data-reason]";
    }
    "[data-thanks]"
}

fn block_of(block: &'static ArticleBlock) -> AnyElement {
    match block {
        ArticleBlock::Steps { items } => div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::List)
            .children(items.iter().enumerate().map(|(index, item)| {
                div()
                    .id(*item)
                    .look(Look::new().flex().items_start().gap_3())
                    .child(div().look(step_number_look()).child(step_number_of(index)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .pt_0p5()
                                    .text_size(px(15.0))
                                    .line_height(rems(1.5)),
                            )
                            .child(*item),
                    )
            }))
            .into_any_element(),
        ArticleBlock::Note {
            text,
            link_label,
            href,
        } => {
            let link_look = cn([note_link_look(), focus_ring()]);
            div()
                .look(
                    Look::new()
                        .bg(theme().info.opacity(0.1))
                        .flex()
                        .items_start()
                        .gap_3()
                        .rounded(theme().radius_xl)
                        .px_4()
                        .py_3()
                        .text_size(px(13.0))
                        .line_height(rems(1.25)),
                )
                .child(
                    InfoIcon::new().look(
                        Look::new()
                            .text_color(theme().info_foreground)
                            .mt_px()
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
                .child(
                    html::inline().child(format!("{text} ")).child(
                        html::anchor()
                            .look(link_look)
                            .href((*href).to_string())
                            .child(*link_label),
                    ),
                )
                .into_any_element()
        }
        ArticleBlock::Paragraph { text } => div()
            .look(Look::new().text_size(px(15.0)).line_height(rems(1.75)))
            .child(*text)
            .into_any_element(),
    }
}

fn step_number_of(index: usize) -> String {
    let number = index + 1;
    number.to_string()
}

fn section_of(section: &'static ArticleSection) -> AnyElement {
    div()
        .id(section.title)
        .look(Look::new().flex().flex_col().gap_4())
        .child(
            div()
                .look(
                    Look::new()
                        .text_lg()
                        .line_height(rems(1.75))
                        .font_weight(FontWeight::SEMIBOLD)
                        .balance(),
                )
                .child(section.title),
        )
        .children(section.blocks.iter().map(|block| block_of(block)))
        .into_any_element()
}

fn related_row_of(related: &'static RelatedArticle) -> AnyElement {
    let link_look = cn([related_link_look(), focus_ring()]);
    div()
        .id(related.href)
        .child(
            html::anchor()
                .look(link_look)
                .href(related.href)
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1())
                        .child(related.title),
                )
                .child(
                    ChevronRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0()
                            .transition(Moves::MOVE, 100, Curve::Default)
                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                    ),
                ),
        )
        .into_any_element()
}

pub struct HelpCenter02 {
    key: Key,
}

component!(HelpCenter02);
ndekoui_gpui::default_new!(HelpCenter02);

#[allow(dead_code)]
impl HelpCenter02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HelpCenter02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let act_and_follow = {
            let session = session.clone();
            move |action: FeedbackAction, selector: &'static str| {
                session.act(action);
                focus_later(selector);
            }
        };
        let answer = {
            let act_and_follow = act_and_follow.clone();
            move |answer: Answer| {
                let selector = follow_of(answer);
                act_and_follow(FeedbackAction::Answered { answer }, selector);
            }
        };
        let home_look = cn([home_link_look(), focus_ring()]);
        let own_contact_look = cn([card_look(), Look::new().flex().flex_col().gap_4().p_5()]);
        let reading_line = format!("{} · {} min read", ARTICLE.updated, ARTICLE.minutes);
        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        cn([
                            Look::new().min_h(kept.min_height()),
                            Look::new()
                                .bg(theme().background)
                                .text_color(theme().foreground)
                                .container()
                                .min_h(vh(100.0))
                                .w_full(),
                        ]),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_6()
                                    .px_4()
                                    .py_6()
                                    .at_container(px(672.0), |look| look.px_8().py_8()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_h_8().items_center().gap_2())
                                    .child(
                                        html::anchor()
                                            .look(home_look)
                                            .href(SITE.home_href)
                                            .child(
                                                CompanyMark::new().seed(SITE.name).size(CompanyMarkSize::Lg),
                                            )
                                            .child(SITE.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child("Help"),
                                    )
                                    .child(div().look(Look::new().flex_1()))
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay"),
                                    ),
                            )
                            .child(
                                Breadcrumb::new()
                                    .child(
                                        BreadcrumbList::new()
                                            .child(
                                                BreadcrumbItem::new()
                                                    .child(
                                                        BreadcrumbLink::new()
                                                            .href(SITE.help_href)
                                                            .child("Help center"),
                                                    ),
                                            )
                                            .child(BreadcrumbSeparator::new())
                                            .child(
                                                BreadcrumbItem::new()
                                                    .child(
                                                        BreadcrumbLink::new()
                                                            .href(SITE.topic_href)
                                                            .child(ARTICLE.topic),
                                                    ),
                                            )
                                            .child(BreadcrumbSeparator::new())
                                            .child(
                                                BreadcrumbItem::new()
                                                    .look(Look::new().min_w_0())
                                                    .child(
                                                        BreadcrumbPage::new()
                                                            .look(Look::new().truncate())
                                                            .child(ARTICLE.title),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .gap_10()
                                            .at_container(
                                                px(768.0),
                                                |look| {
                                                    look
                                                        .grid_columns(&[Track::Fr(1.0), Track::Rem(18.0)])
                                                        .gap_12()
                                                },
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col().gap_10())
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_8())
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col().gap_3())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_2xl()
                                                                            .line_height(rems(2.0))
                                                                            .font_weight(FontWeight::SEMIBOLD)
                                                                            .balance()
                                                                            .at_container(
                                                                                px(384.0),
                                                                                |look| look.text_3xl().line_height(rems(2.25)),
                                                                            ),
                                                                    )
                                                                    .child(ARTICLE.title),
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
                                                                    .child(reading_line),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_base()
                                                                            .line_height(rems(1.75)),
                                                                    )
                                                                    .child(ARTICLE.lead),
                                                            ),
                                                    )
                                                    .children(
                                                        SECTIONS.iter().map(|section| section_of(section)),
                                                    ),
                                            )
                                            .child(
                                                FeedbackCard::new(state.clone())
                                                    .when_some(
                                                        session.pressed(),
                                                        |parent, pressed| parent.pressed(pressed),
                                                    )
                                                    .on_answer(answer)
                                                    .on_type({
                                                        let session = session.clone();
                                                        move |value: String| {
                                                            session.act(FeedbackAction::Typed { value })
                                                        }
                                                    })
                                                    .on_send({
                                                        let act_and_follow = act_and_follow.clone();
                                                        move |_| act_and_follow(
                                                            FeedbackAction::Sent,
                                                            "[data-thanks]",
                                                        )
                                                    })
                                                    .on_skip({
                                                        let act_and_follow = act_and_follow.clone();
                                                        move |_| act_and_follow(
                                                            FeedbackAction::Skipped,
                                                            "[data-thanks]",
                                                        )
                                                    })
                                                    .on_change(move |_| act_and_follow(
                                                        FeedbackAction::Changed,
                                                        "[data-answer-yes]",
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_8())
                                            .role(Role::Complementary)
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_2())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .px_1()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .child("Related articles"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col())
                                                            .role(Role::List)
                                                            .children(
                                                                RELATED.iter().map(|related| related_row_of(related)),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(own_contact_look)
                                                    .role(Role::Region)
                                                    .aria_label("Contact support")
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().items_center().gap_3())
                                                            .child(
                                                                Avatar::new()
                                                                    .look(Look::new().size_9())
                                                                    .seed(CONTACT.person),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_size(px(13.0))
                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child("Still stuck?"),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0)),
                                                                            )
                                                                            .child(format!("{}, {}", CONTACT.person, CONTACT.role)),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(CONTACT.lead),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_wrap().gap_2())
                                                            .child(
                                                                Button::new()
                                                                    .size(ButtonSize::Sm)
                                                                    .href(CONTACT.chat_href)
                                                                    .child("Start a chat"),
                                                            )
                                                            .child(
                                                                Button::new()
                                                                    .size(ButtonSize::Sm)
                                                                    .variant(ButtonVariant::Outline)
                                                                    .href(CONTACT.email_href)
                                                                    .child("Email us"),
                                                            ),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe())
                    .child(kept.probe()),
            )
    }
}
