pub mod data;
pub mod feedback_card;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronRightIcon, InfoIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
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

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const NOTE_LINK: &str =
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline";

const RELATED_LINK: &str = "group hover:bg-foreground/[0.03] flex items-center gap-2 rounded-lg px-2 py-2 text-[13px] transition-colors duration-100";

const STEP_NUMBER: &str = "keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-medium tabular-nums";

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the selector of what it focuses.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Focuses what the selector finds in the block once the page has drawn it.
/// A script moves the focus, since Dioxus desktop and mobile run Rust
/// outside the page.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`)?.focus();
});
"#;

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let source = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = source.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

/// Where the focus goes after an answer: the controls a person used leave with the question.
fn follow_of(answer: Answer) -> &'static str {
    if answer == Answer::No {
        return "[data-reason]";
    }
    "[data-thanks]"
}

fn block_of(block: &'static ArticleBlock) -> Element {
    match block {
        ArticleBlock::Steps { items } => rsx! {
            ol { class: "flex flex-col gap-3",
                for (index, item) in items.iter().enumerate() {
                    li { key: "{item}", class: "flex items-start gap-3",
                        span { class: STEP_NUMBER, {step_number_of(index)} }
                        span { class: "pt-0.5 text-[15px] leading-6 text-pretty", "{item}" }
                    }
                }
            }
        },
        ArticleBlock::Note {
            text,
            link_label,
            href,
        } => {
            let link_class = cn(&[NOTE_LINK, FOCUS_RING]);
            rsx! {
                p { class: "bg-info/10 flex items-start gap-3 rounded-xl px-4 py-3 text-[13px] leading-5",
                    InfoIcon { class: "text-info-foreground mt-px size-4 shrink-0" }
                    span {
                        "{text} "
                        a { href: *href, class: link_class, "{link_label}" }
                    }
                }
            }
        }
        ArticleBlock::Paragraph { text } => rsx! {
            p { class: "text-[15px] leading-7 text-pretty", "{text}" }
        },
    }
}

fn step_number_of(index: usize) -> String {
    let number = index + 1;
    number.to_string()
}

fn section_of(section: &'static ArticleSection) -> Element {
    rsx! {
        section { key: "{section.title}", class: "flex flex-col gap-4",
            h2 { class: "text-lg font-semibold text-balance", "{section.title}" }
            for block in section.blocks.iter() {
                {block_of(block)}
            }
        }
    }
}

fn related_row_of(related: &'static RelatedArticle) -> Element {
    let link_class = cn(&[RELATED_LINK, FOCUS_RING]);
    rsx! {
        li { key: "{related.href}",
            a { href: related.href, class: link_class,
                span { class: "min-w-0 flex-1 text-pretty", "{related.title}" }
                ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" }
            }
        }
    }
}

/// A help article with a short feedback question under it: Yes thanks the reader, No asks what was
/// missing and sends it to the people who write the articles.
#[component]
pub fn HelpCenter02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let related_id = use_id();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let act_and_follow = move |action: FeedbackAction, selector: &'static str| {
        session.act(action);
        focus_later(session.mark(), selector);
    };
    let answer = move |answer: Answer| {
        let selector = follow_of(answer);
        act_and_follow(FeedbackAction::Answered { answer }, selector);
    };
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let contact_class = cn(&[CARD, "flex flex-col gap-4 p-5"]);
    let reading_line = format!("{} · {} min read", ARTICLE.updated, ARTICLE.minutes);
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-5xl flex-col gap-6 px-4 py-6 @2xl:px-8 @2xl:py-8",
                    header { class: "flex min-h-8 items-center gap-2",
                        a { href: SITE.home_href, class: home_class,
                            CompanyMark { seed: SITE.name, size: CompanyMarkSize::Lg }
                            "{SITE.name}"
                        }
                        span { class: "text-muted-foreground text-sm", "Help" }
                        span { class: "flex-1" }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                    }
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink { href: SITE.help_href, "Help center" }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem {
                                BreadcrumbLink { href: SITE.topic_href, "{ARTICLE.topic}" }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { class: "min-w-0",
                                BreadcrumbPage { class: "truncate", "{ARTICLE.title}" }
                            }
                        }
                    }
                    div { class: "grid gap-10 @3xl:grid-cols-[minmax(0,1fr)_18rem] @3xl:gap-12",
                        div { class: "flex min-w-0 flex-col gap-10",
                            article { class: "flex flex-col gap-8",
                                header { class: "flex flex-col gap-3",
                                    h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                                        "{ARTICLE.title}"
                                    }
                                    p { class: "text-muted-foreground text-xs tabular-nums",
                                        "{reading_line}"
                                    }
                                    p { class: "text-muted-foreground text-base leading-7 text-pretty",
                                        "{ARTICLE.lead}"
                                    }
                                }
                                for section in SECTIONS.iter() {
                                    {section_of(section)}
                                }
                            }
                            FeedbackCard {
                                state: state.clone(),
                                pressed: session.pressed(),
                                on_answer: answer,
                                on_type: move |value: String| session.act(FeedbackAction::Typed { value }),
                                on_send: move |_| act_and_follow(FeedbackAction::Sent, "[data-thanks]"),
                                on_skip: move |_| act_and_follow(FeedbackAction::Skipped, "[data-thanks]"),
                                on_change: move |_| act_and_follow(FeedbackAction::Changed, "[data-answer-yes]"),
                            }
                        }
                        aside { class: "flex flex-col gap-8",
                            section {
                                aria_labelledby: related_id.clone(),
                                class: "flex flex-col gap-2",
                                h2 {
                                    id: related_id.clone(),
                                    class: "px-1 text-[13px] font-medium",
                                    "Related articles"
                                }
                                ul { class: "flex flex-col",
                                    for related in RELATED.iter() {
                                        {related_row_of(related)}
                                    }
                                }
                            }
                            section {
                                aria_label: "Contact support",
                                class: contact_class,
                                div { class: "flex items-center gap-3",
                                    Avatar { seed: CONTACT.person, class: "size-9" }
                                    div { class: "flex min-w-0 flex-col",
                                        p { class: "text-[13px] font-medium", "Still stuck?" }
                                        p { class: "text-muted-foreground text-xs",
                                            "{CONTACT.person}, {CONTACT.role}"
                                        }
                                    }
                                }
                                p { class: "text-muted-foreground text-[13px] text-pretty",
                                    "{CONTACT.lead}"
                                }
                                div { class: "flex flex-wrap gap-2",
                                    Button {
                                        size: ButtonSize::Sm,
                                        href: CONTACT.chat_href,
                                        "Start a chat"
                                    }
                                    Button {
                                        size: ButtonSize::Sm,
                                        variant: ButtonVariant::Outline,
                                        href: CONTACT.email_href,
                                        "Email us"
                                    }
                                }
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
