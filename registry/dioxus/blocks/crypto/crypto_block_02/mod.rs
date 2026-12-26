pub mod data;
pub mod panel;
pub mod swap_card;
pub mod swap_quote;
pub mod token_field;
pub mod wallet;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::data::{POOLS, QUESTIONS, depth_words_of};
use self::panel::SURFACE;
use self::swap_card::SwapCard;
use self::wallet::{WALLET_ADDRESS, WALLET_NAME, usd_of};
use crate::components::ui::address_text::AddressText;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const PAGE: &str = "bg-background text-foreground min-h-dvh w-full";

const CONTENT: &str = "mx-auto flex w-full max-w-5xl flex-col gap-8 px-4 py-6 md:px-6 md:py-12";

const FIGURE: &str = "px-3 py-2.5 text-end tabular-nums";

#[component]
fn PoolTable() -> Element {
    rsx! {
        section { class: cn(&[SURFACE, "overflow-hidden"]),
            h2 { class: "px-5 pt-4 pb-2 text-sm font-medium", "Pools this page uses" }
            div { class: "overflow-x-auto px-2 pb-2",
                table { class: "w-full text-[13px]",
                    thead {
                        tr { class: "text-muted-foreground text-xs",
                            th { scope: "col", class: "px-3 py-2 text-start font-normal", "Pair" }
                            th { scope: "col", class: "px-3 py-2 text-end font-normal", "Depth" }
                            th { scope: "col", class: "px-3 py-2 text-end font-normal max-sm:hidden", "Traded today" }
                        }
                    }
                    tbody {
                        for pool in POOLS.iter() {
                            tr { key: "{pool.first}", class: "border-border border-t",
                                td { class: "px-3 py-2.5",
                                    span { class: "flex items-center gap-2 whitespace-nowrap",
                                        TokenMark { seed: pool.first, size: TokenMarkSize::Sm }
                                        "{pool.first} and {pool.second}"
                                    }
                                }
                                td { class: FIGURE,
                                    {usd_of(pool.depth_usd)}
                                    span { class: "text-muted-foreground block text-xs", {depth_words_of(pool)} }
                                }
                                td { class: cn(&[FIGURE, "max-sm:hidden"]), {usd_of(pool.traded_usd)} }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CryptoBlock02() -> Element {
    rsx! {
        div { class: PAGE,
            main { class: CONTENT,
                header { class: "flex flex-wrap items-center justify-between gap-3",
                    div { class: "flex min-w-0 flex-col gap-1",
                        h1 { class: "text-xl font-semibold text-balance", "Swap tokens" }
                        p { class: "text-muted-foreground text-[13px] text-pretty",
                            "The route, the fee and the least you receive are shown before you confirm."
                        }
                    }
                    span { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-md px-2.5 py-1.5",
                        TokenMark { seed: WALLET_NAME, size: TokenMarkSize::Xs }
                        AddressText { value: WALLET_ADDRESS, is_copyable: false }
                    }
                }
                div { class: "grid items-start gap-6 lg:grid-cols-[minmax(0,28rem)_minmax(0,1fr)]",
                    SwapCard {}
                    div { class: "flex min-w-0 flex-col gap-6",
                        PoolTable {}
                        dl { class: "flex flex-col gap-5 px-1",
                            for question in QUESTIONS.iter() {
                                div { key: "{question.title}", class: "flex flex-col gap-1",
                                    dt { class: "text-[13px] font-medium", "{question.title}" }
                                    dd { class: "text-muted-foreground max-w-prose text-[13px] text-pretty", "{question.answer}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
