pub mod data;
pub mod help_search;
pub mod matching;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CalendarCheckIcon, ChevronRightIcon, Icon, IconProps, ReceiptIcon, RocketIcon, ShieldCheckIcon,
    UsersIcon, WalletIcon,
};
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::{ARTICLES, Article, CATEGORIES, CONTACT, Category, CategoryId, POPULAR_IDS, SITE};
use self::help_search::{HelpSearch, category_title_of};
use self::matching::{count_in, matches_of, total_in, words_of};
use self::session::{
    HelpAction, HelpState, LOOP_AFTER_MS, initial, reducer, resting, script, suggestions_in,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HERO: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative isolate z-10 flex flex-col items-center gap-4 rounded-2xl px-5 py-10 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:py-14";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const CATEGORY_LINK: &str = "group hover:bg-foreground/[0.02] flex h-full items-start gap-3 p-4 transition-[opacity,background-color] duration-200";

const POPULAR_LINK: &str = "group hover:bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-3 py-2.5 transition-colors duration-100";

const GLYPH: &str = "text-muted-foreground size-4";

const UNIT_LABELS: [&str; 3] = ["articles", "article", "matching"];

fn glyph_of(category: CategoryId) -> Icon {
    match category {
        CategoryId::Start => RocketIcon,
        CategoryId::Payroll => CalendarCheckIcon,
        CategoryId::People => UsersIcon,
        CategoryId::Taxes => ReceiptIcon,
        CategoryId::Payments => WalletIcon,
        CategoryId::Account => ShieldCheckIcon,
    }
}

fn is_popular(article: &&'static Article) -> bool {
    POPULAR_IDS.contains(&article.id)
}

fn unit_of(count: usize, is_searching: bool) -> &'static str {
    if is_searching {
        return "matching";
    }
    if count == 1 {
        return "article";
    }
    "articles"
}

fn unit_labels() -> Vec<String> {
    let labels = UNIT_LABELS.map(str::to_string);
    labels.to_vec()
}

fn none_look_of(has_none: bool) -> &'static str {
    if has_none {
        return "opacity-45";
    }
    ""
}

fn count_of(category: CategoryId, is_searching: bool, matches: &[&'static Article]) -> usize {
    if is_searching {
        return count_in(matches, category);
    }
    total_in(category)
}

fn match_line_of(state: &HelpState, count: usize) -> String {
    let words = words_of(&state.query);
    let has_words = !words.is_empty();
    let is_listed = state.is_open && has_words;
    if !is_listed {
        return String::new();
    }
    if count == 0 {
        return "No article matches".to_string();
    }
    if count == 1 {
        return "1 article matches".to_string();
    }
    format!("{count} articles match")
}

fn glyph_view_of(category: CategoryId) -> Element {
    let props = IconProps {
        class: Some(GLYPH.to_string()),
        ..IconProps::default()
    };
    let icon = glyph_of(category);
    icon(props)
}

/// A topic with its articles counted: all of them, or the matching ones while a search runs.
#[component]
fn CategoryCard(category: &'static Category, count: usize, is_searching: bool) -> Element {
    let has_none = is_searching && count == 0;
    let none_look = none_look_of(has_none);
    let class = cn(&[CARD, CATEGORY_LINK, none_look, FOCUS_RING]);
    let value = count as f64;
    let unit = unit_of(count, is_searching);
    rsx! {
        li {
            a { href: category.href, class,
                span { class: "keycap-3d flex size-9 shrink-0 items-center justify-center rounded-lg",
                    {glyph_view_of(category.id)}
                }
                span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    span { class: "text-[13px] font-medium", "{category.title}" }
                    span { class: "text-muted-foreground text-xs text-pretty", "{category.lead}" }
                }
                span { class: "text-muted-foreground flex shrink-0 items-baseline gap-1 text-xs tabular-nums",
                    MotionNumber { value }
                    WordRoll { text: unit, labels: unit_labels() }
                }
            }
        }
    }
}

fn popular_row_of(article: &'static Article) -> Element {
    let link_class = cn(&[POPULAR_LINK, FOCUS_RING]);
    let category_title = category_title_of(article);
    rsx! {
        li { key: "{article.id}",
            a { href: article.href, class: link_class,
                span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    span { class: "truncate text-[13px] font-medium", "{article.title}" }
                    span { class: "text-muted-foreground text-xs", "{category_title}" }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" }
            }
        }
    }
}

/// A help center home: a search that suggests articles as you type while the topics below count
/// the matches, popular articles and a way to reach support.
#[component]
pub fn HelpCenter01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let topics_id = use_id();
    let popular_id = use_id();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let matches = matches_of(&state.query);
    let suggestions = suggestions_in(&state);
    let words = words_of(&state.query);
    let is_searching = !words.is_empty();
    let match_count = matches.len();
    let match_line = match_line_of(&state, match_count);
    let message = spoken_unless(is_autoplaying, &match_line).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let popular_class = cn(&[CARD, "flex flex-col p-1"]);
    let contact_class = cn(&[CARD, "flex flex-col gap-4 self-start p-5"]);
    let popular = ARTICLES.iter().filter(is_popular);
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-5xl flex-col gap-10 px-4 py-6 @2xl:px-8 @2xl:py-8",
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
                    section { class: HERO,
                        Wash {}
                        h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                            "How can we help?"
                        }
                        p { class: "text-muted-foreground max-w-md text-sm text-pretty",
                            "Search the guides, or start from a topic below."
                        }
                        HelpSearch {
                            query: state.query.clone(),
                            is_open: state.is_open,
                            active_index: state.active_index,
                            suggestions,
                            match_count,
                            pressed: session.pressed(),
                            is_demonstrating: is_autoplaying,
                            on_type: move |value: String| session.act(HelpAction::Typed { value }),
                            on_focus: move |_| session.act(HelpAction::Focused),
                            on_move: move |by: i32| session.act(HelpAction::Moved { by }),
                            on_escape: move |_| session.act(HelpAction::Escaped),
                            on_close: move |_| session.act(HelpAction::Closed),
                        }
                    }
                    section {
                        aria_labelledby: topics_id.clone(),
                        class: "flex flex-col gap-3",
                        h2 {
                            id: topics_id.clone(),
                            class: "px-1 text-[13px] font-medium",
                            "Topics"
                        }
                        ul { class: "grid gap-3 @lg:grid-cols-2 @3xl:grid-cols-3",
                            for category in CATEGORIES.iter() {
                                CategoryCard {
                                    key: "{category.title}",
                                    category,
                                    count: count_of(category.id, is_searching, &matches),
                                    is_searching,
                                }
                            }
                        }
                    }
                    div { class: "grid gap-10 @3xl:grid-cols-[minmax(0,1fr)_20rem] @3xl:gap-8",
                        section {
                            aria_labelledby: popular_id.clone(),
                            class: "flex flex-col gap-3",
                            h2 {
                                id: popular_id.clone(),
                                class: "px-1 text-[13px] font-medium",
                                "Popular articles"
                            }
                            ul { class: popular_class,
                                for article in popular {
                                    {popular_row_of(article)}
                                }
                            }
                        }
                        section {
                            aria_label: "Contact support",
                            class: contact_class,
                            div { class: "flex items-center gap-3",
                                Avatar { seed: CONTACT.person, class: "size-10" }
                                div { class: "flex min-w-0 flex-col",
                                    p { class: "text-sm font-medium", "{CONTACT.person}" }
                                    p { class: "text-muted-foreground text-xs", "{CONTACT.role}" }
                                }
                            }
                            div { class: "flex flex-col gap-1",
                                p { class: "text-[13px] font-medium", "Still stuck?" }
                                p { class: "text-muted-foreground text-[13px] text-pretty",
                                    "{CONTACT.lead}"
                                }
                                p { class: "text-muted-foreground text-xs", "{CONTACT.hours}" }
                            }
                            div { class: "flex flex-wrap gap-2",
                                Button { href: CONTACT.chat_href, "Start a chat" }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    href: CONTACT.email_href,
                                    "Email us"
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
