pub mod ask_bar;
pub mod data;
pub mod figures;
pub mod needs_you;
pub mod quick_actions;
pub mod session;
pub mod trend_cards;

use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::ask_bar::AskBar;
use self::data::{PERSON, WORKSPACE};
use self::figures::Figures;
use self::needs_you::NeedsYou;
use self::quick_actions::QuickActions;
use self::session::{
    HomeAction, LOOP_AFTER_MS, initial, reducer, resting, script, waiting_count_of,
};
use self::trend_cards::{SpendCard, TasksCard};

/// An AI product's home page: the day's figures, a question field that
/// answers about the runs, shortcuts, the agents waiting for the person and
/// the week's spend and tasks. The demonstration asks a question and
/// approves the first draft while the agents keep arriving.
#[component]
pub fn AiProduct02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut has_rolled = use_signal(|| false);
    let is_in_view = session.is_in_view();
    // The counts roll up once, the first time the page is seen.
    use_effect(use_reactive!(|is_in_view| {
        if is_in_view {
            has_rolled.set(true);
        }
    }));
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let is_rolled = has_rolled() || should_reduce_motion();
    let waiting = waiting_count_of(&state);
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_streaming = !should_reduce_motion();
    let is_ask_pressed = pressed == Some("ask");
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "bg-background text-foreground @container min-h-[88rem] w-full @3xl:min-h-[50rem]",
            div { class: "mx-auto flex max-w-5xl flex-col gap-5 px-4 py-6 @2xl:px-6 @2xl:py-8",
                header { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                    div { class: "flex min-w-0 items-center gap-2.5",
                        CompanyMark { seed: WORKSPACE.name, size: CompanyMarkSize::Lg }
                        div { class: "flex min-w-0 flex-col",
                            h1 { class: "truncate text-lg font-semibold", "Home" }
                            p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                                "{WORKSPACE.name}"
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                    }
                    div { class: "flex items-center gap-3",
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                        span { class: "flex items-center gap-2 text-[13px]",
                            Avatar { seed: PERSON.name, class: "size-7" }
                            "{PERSON.name}"
                        }
                    }
                }
                Figures { is_rolled, waiting: waiting as f64 }
                AskBar {
                    question: state.question.clone(),
                    answer_id: state.answer_id,
                    is_streaming,
                    is_ask_pressed,
                    on_type: move |text: String| session.act(HomeAction::QuestionTyped(text)),
                    on_ask: move |_| session.act(HomeAction::Asked),
                    on_pick: move |id| session.act(HomeAction::SuggestionPicked(id)),
                }
                QuickActions {}
                div { class: "grid gap-5 @3xl:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)] @3xl:items-start",
                    NeedsYou {
                        arrived: state.arrived,
                        resolved: state.resolved.clone(),
                        waiting,
                        pressed,
                        on_act: move |id| session.act(HomeAction::Resolved(id)),
                    }
                    div { class: "flex flex-col gap-5",
                        SpendCard { is_rolled }
                        TasksCard { is_rolled }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
