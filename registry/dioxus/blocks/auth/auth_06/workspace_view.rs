use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FolderIcon, HomeIcon, InboxIcon, LockIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;

use super::data::{
    ADDRESS_HOST, FALLBACK_PERSON, FALLBACK_WORKSPACE, initial_of, projects_of, shown_or,
};
use super::rules::slug_of;

const WINDOW: &str = "bg-card hairline-ring ring-border w-full max-w-2xl overflow-hidden rounded-xl shadow-lg shadow-black/5";

const PROJECT: &str = "bg-foreground/[0.035] flex items-center gap-3 rounded-lg p-3 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0";

const NAV_ROW: &str =
    "text-muted-foreground flex items-center gap-2 rounded-md px-2 py-1.5 text-[13px]";

fn address_of(workspace: &str) -> String {
    let slug = slug_of(workspace);
    if slug.is_empty() {
        return format!("your-workspace.{ADDRESS_HOST}");
    }
    format!("{slug}.{ADDRESS_HOST}")
}

#[component]
pub fn WorkspaceView(
    workspace: Signal<String>,
    person: Signal<String>,
    color: Signal<String>,
    team: Signal<String>,
) -> Element {
    let workspace_name = shown_or(&workspace.read(), FALLBACK_WORKSPACE);
    let person_name = shown_or(&person.read(), FALLBACK_PERSON);
    let address = address_of(&workspace.read());
    let team_name = team();
    let projects = projects_of(&team_name);
    let initial = initial_of(&workspace_name);
    rsx! {
        div { class: WINDOW,
            div { class: "flex items-center gap-3 px-4 py-3",
                div { class: "bg-foreground/[0.05] text-muted-foreground mx-auto flex min-w-0 max-w-full items-center gap-1.5 rounded-full px-3 py-1 text-xs",
                    LockIcon { class: "size-3 shrink-0" }
                    span { class: "truncate", "{address}" }
                }
            }
            div { class: "grid min-h-80 sm:grid-cols-[12rem_minmax(0,1fr)]",
                div { class: "bg-sidebar hidden flex-col gap-1 p-3 sm:flex",
                    div { class: "flex items-center gap-2 px-1 pb-3",
                        span {
                            class: "flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-semibold text-white transition-colors duration-200",
                            style: "background-color:{color}",
                            Swap { swap_key: initial.clone(), "{initial}" }
                        }
                        span { class: "truncate text-[13px] font-semibold", "{workspace_name}" }
                    }
                    span { class: NAV_ROW,
                        HomeIcon { class: "size-4" }
                        "Home"
                    }
                    span { class: NAV_ROW,
                        InboxIcon { class: "size-4" }
                        "Inbox"
                    }
                    div { class: "mt-auto flex items-center gap-2 px-1 pt-6",
                        Avatar { seed: person_name.clone(), class: "size-6" }
                        span { class: "text-muted-foreground truncate text-xs", "{person_name}" }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-4 p-5",
                    div { class: "min-w-0",
                        p { class: "truncate text-base font-semibold", "{workspace_name}" }
                        p { class: "text-muted-foreground truncate text-xs",
                            "{team_name} team, owned by {person_name}"
                        }
                    }
                    div { class: "flex flex-col gap-2",
                        for project in projects {
                            div { key: "{project}", class: PROJECT,
                                span {
                                    class: "flex size-7 shrink-0 items-center justify-center rounded-md text-white transition-colors duration-200",
                                    style: "background-color:{color}",
                                    FolderIcon { class: "size-3.5" }
                                }
                                span { class: "truncate text-[13px] font-medium", "{project}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
