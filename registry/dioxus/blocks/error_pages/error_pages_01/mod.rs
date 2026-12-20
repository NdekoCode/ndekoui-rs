pub mod data;
pub mod matching;
pub mod page_search;
pub mod session;
pub mod trail_map;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, Icon, IconProps};
use ndekoui_dioxus::{cn, use_id};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{POPULAR, SITE};
use self::matching::words_of;
use self::page_search::PageSearch;
use self::session::{
    LOOP_AFTER_MS, SearchAction, SearchState, initial, reducer, resting, script, suggestions_in,
};
use self::trail_map::TrailMap;

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const POPULAR_LINK: &str = "group hover:bg-foreground/[0.04] flex items-center gap-3 rounded-xl p-2 transition-colors duration-100";

const POPULAR_GLYPH: &str = "text-muted-foreground size-4";

fn match_line_of(state: &SearchState, count: usize) -> String {
    let words = words_of(&state.query);
    let has_words = !words.is_empty();
    let is_listed = state.is_open && has_words;
    if !is_listed {
        return String::new();
    }
    if count == 0 {
        return "No page matches".to_string();
    }
    if count == 1 {
        return "1 suggestion".to_string();
    }
    format!("{count} suggestions")
}

fn popular_glyph_of(icon: Icon) -> Element {
    let props = IconProps {
        class: Some(POPULAR_GLYPH.to_string()),
        ..IconProps::default()
    };
    icon(props)
}

/// A calm 404 with a search that suggests pages as you type, popular pages and Go home: on the
/// folded map above, the trail that stops at the fold draws itself on to a pin once a page
/// matches.
#[component]
pub fn ErrorPages01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let popular_id = use_id();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let suggestions = suggestions_in(&state);
    let is_found = !suggestions.is_empty();
    let match_line = match_line_of(&state, suggestions.len());
    let message = spoken_unless(is_autoplaying, &match_line).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let popular_class = cn(&[POPULAR_LINK, FOCUS_RING]);
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container flex min-h-dvh w-full flex-col",
                header { class: "flex min-h-16 items-center gap-3 px-4 @2xl:px-8",
                    a { href: SITE.home_href, class: home_class,
                        CompanyMark { seed: SITE.name, size: CompanyMarkSize::Lg }
                        "{SITE.name}"
                    }
                    span { class: "flex-1" }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: move |_| session.restart(),
                        label: "Replay",
                    }
                }
                main { class: "flex flex-1 flex-col items-center px-4 pt-4 pb-16 @2xl:pt-8",
                    div { class: "flex w-full max-w-xl flex-col items-center gap-8",
                        TrailMap { is_found }
                        div { class: "flex flex-col items-center gap-3 text-center",
                            p { class: "text-muted-foreground text-xs tabular-nums",
                                "Error 404"
                            }
                            h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                                "Page not found"
                            }
                            p { class: "text-muted-foreground max-w-md text-sm text-pretty",
                                "The link may be old, or the guide moved when we grouped the routes by region. Search for it, or start from a popular page."
                            }
                            p { class: "text-muted-foreground font-mono text-xs break-all",
                                "{SITE.missing_address}"
                            }
                        }
                        PageSearch {
                            query: state.query.clone(),
                            is_open: state.is_open,
                            active_index: state.active_index,
                            suggestions,
                            pressed: session.pressed(),
                            is_demonstrating: is_autoplaying,
                            on_type: move |value: String| session.act(SearchAction::Typed { value }),
                            on_focus: move |_| session.act(SearchAction::Focused),
                            on_move: move |by: i32| session.act(SearchAction::Moved { by }),
                            on_escape: move |_| session.act(SearchAction::Escaped),
                            on_close: move |_| session.act(SearchAction::Closed),
                        }
                        section {
                            aria_labelledby: popular_id.clone(),
                            class: "flex w-full flex-col gap-2",
                            h2 {
                                id: popular_id,
                                class: "px-2 text-[13px] font-medium",
                                "Popular pages"
                            }
                            ul { class: "bg-foreground/[0.025] grid gap-1 rounded-2xl p-1.5 @md:grid-cols-2",
                                for page in POPULAR {
                                    li { key: "{page.href}",
                                        a {
                                            href: page.href,
                                            class: popular_class.clone(),
                                            span { class: "keycap-3d flex size-8 shrink-0 items-center justify-center rounded-lg",
                                                {popular_glyph_of(page.icon)}
                                            }
                                            span { class: "flex min-w-0 flex-col",
                                                span { class: "text-[13px] font-medium",
                                                    "{page.title}"
                                                }
                                                span { class: "text-muted-foreground truncate text-xs",
                                                    "{page.lead}"
                                                }
                                            }
                                            ArrowRightIcon { class: "text-muted-foreground ms-auto size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" }
                                        }
                                    }
                                }
                            }
                        }
                        Button { size: ButtonSize::Lg, href: SITE.home_href, "Go home" }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
