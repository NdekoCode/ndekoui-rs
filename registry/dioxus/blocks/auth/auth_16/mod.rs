pub mod data;
pub mod parts;
pub mod television;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MonitorIcon, SmartphoneIcon};

use crate::components::ui::auth_card::{AuthCard, StepSwap, SubmitButton, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{
    APPROVE_MS, CODE_SECONDS, LINK_PAGE, PERSON, PRODUCT_NAME, Screen, code_at, code_problem_of,
};
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::television::Television;

const TYPE_CODE: &str = "type";

const CONFIRM: &str = "confirm";

const FINISHED: &str = "finished";

fn announcement_of(screen: Screen) -> &'static str {
    match screen {
        Screen::Waiting => "",
        Screen::Expired => "The code on the television has expired",
        Screen::Denied => "The television was refused",
        Screen::SignedIn => "The television is signed in",
    }
}

fn finished_title_of(screen: Screen) -> &'static str {
    if screen == Screen::SignedIn {
        return "Look at your television";
    }
    "Television refused"
}

fn finished_line_of(screen: Screen) -> &'static str {
    if screen == Screen::SignedIn {
        return "It is signed in as you. You can put this phone down.";
    }
    "It stays signed out. If you did not ask for this, nothing else is needed."
}

#[component]
pub fn Auth16() -> Element {
    let mut screen = use_signal(|| Screen::Waiting);
    let mut turn = use_signal(|| 0_usize);
    let mut seconds = use_countdown();
    let mut step = use_signal(|| TYPE_CODE);
    let mut has_moved = use_signal(|| false);
    let mut code = use_signal(String::new);
    let mut code_error = use_signal(|| None::<String>);
    let mut is_approving = use_signal(|| false);

    use_hook(move || seconds.set(CODE_SECONDS));

    use_effect(move || {
        let is_over = seconds() == 0;
        let was_waiting = *screen.peek() == Screen::Waiting;
        if is_over && was_waiting {
            screen.set(Screen::Expired);
        }
    });

    use_delay(is_approving, APPROVE_MS, move || {
        is_approving.set(false);
        screen.set(Screen::SignedIn);
        step.set(FINISHED);
    });

    let mut new_code = move || {
        turn += 1;
        seconds.set(CODE_SECONDS);
        code.set(String::new());
        code_error.set(None);
        is_approving.set(false);
        screen.set(Screen::Waiting);
        step.set(TYPE_CODE);
    };

    let check = move |event: FormEvent| {
        event.prevent_default();
        let problem = code_problem_of(&code.peek(), *turn.peek(), *screen.peek());
        let has_problem = problem.is_some();
        code_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        has_moved.set(true);
        step.set(CONFIRM);
    };

    let refuse = move |_| {
        screen.set(Screen::Denied);
        step.set(FINISHED);
    };

    let current = screen();
    let is_live = current == Screen::Waiting;
    let shown_code = code_at(turn());
    let takes_focus = *has_moved.peek();

    let shown_step = match step() {
        TYPE_CODE => rsx! {
            StepTitle { title: "Link a television", takes_focus,
                "Type the code you see on the big screen."
            }
            form { novalidate: true, onsubmit: check, class: "flex flex-col gap-4",
                TextField {
                    label: "Code",
                    placeholder: "FERN-0000",
                    hint: "Four letters and four digits. The hyphen is optional.",
                    value: code,
                    error: code_error,
                }
                SubmitButton { label: "Continue", working_label: "Checking", is_working: false }
            }
        },
        CONFIRM => rsx! {
            StepTitle { title: "Is this your television?", takes_focus: true,
                "Approve only if you can see it right now."
            }
            dl { class: "bg-foreground/[0.035] grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-2 rounded-lg p-4 text-[13px]",
                dt { class: "text-muted-foreground", "Device" }
                dd { class: "truncate text-right font-medium", "Living room television" }
                dt { class: "text-muted-foreground", "Code" }
                dd { class: "text-right font-medium tabular-nums", "{shown_code}" }
                dt { class: "text-muted-foreground", "Signs in as" }
                dd { class: "truncate text-right font-medium", "{PERSON}" }
            }
            if is_live {
                form {
                    onsubmit: move |event: FormEvent| {
                        event.prevent_default();
                        is_approving.set(true);
                    },
                    class: "flex flex-col gap-2",
                    SubmitButton {
                        label: "Approve",
                        working_label: "Signing the television in",
                        is_working: is_approving(),
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        class: "w-full",
                        disabled: is_approving(),
                        onclick: refuse,
                        "Refuse"
                    }
                }
            } else {
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "The code expired while you were here. Ask the television for a new one."
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| new_code(),
                    "Get a new code"
                }
            }
        },
        _ => rsx! {
            StepTitle { title: finished_title_of(current), takes_focus: true, "{finished_line_of(current)}" }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| new_code(),
                "Link again"
            }
        },
    };

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-8 px-4 py-6 sm:px-8",
            LiveRegion { message: announcement_of(current) }
            header { class: "mx-auto w-full max-w-6xl",
                BrandLine { name: PRODUCT_NAME,
                    MonitorIcon { class: "size-4" }
                }
            }
            main { class: "mx-auto grid w-full max-w-6xl flex-1 items-center gap-10 lg:grid-cols-[minmax(0,1fr)_25rem]",
                Television {
                    screen: current,
                    turn: turn(),
                    seconds: seconds(),
                    on_new_code: move |_| new_code(),
                }
                div { class: "flex flex-col items-center gap-3",
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        SmartphoneIcon { class: "size-3.5" }
                        "On your phone, {LINK_PAGE}"
                    }
                    AuthCard {
                        StepSwap { step_key: step(), {shown_step} }
                    }
                }
            }
        }
    }
}
