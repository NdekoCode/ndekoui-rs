use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronsUpDownIcon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::workspace_switcher::parts::workspace::{SWITCH_CHEVRON, SWITCH_TRIGGER};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Environment {
    Production,
    Staging,
    Preview,
}

impl Environment {
    const ALL: [Self; 3] = [Self::Production, Self::Staging, Self::Preview];

    fn parse(value: &str) -> Self {
        match value {
            "Production" => Self::Production,
            "Staging" => Self::Staging,
            _ => Self::Preview,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Production => "Production",
            Self::Staging => "Staging",
            Self::Preview => "Preview",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Production => "Real customers, real orders",
            Self::Staging => "A copy that changes every night",
            Self::Preview => "Made for the branch price-tags",
        }
    }

    fn dot(self) -> &'static str {
        match self {
            Self::Production => "bg-destructive",
            Self::Staging => "bg-warning",
            Self::Preview => "bg-info",
        }
    }
}

const DOT: &str = "size-2 shrink-0 rounded-full transition-colors duration-150";

const GUARD_WORD: &str = "production";

const NOTE: &str =
    "flex items-start gap-2 rounded-lg px-3 py-2.5 text-xs transition-colors duration-200";

fn note_look_of(environment: Environment) -> &'static str {
    if environment == Environment::Production {
        return "bg-destructive/10 text-destructive-ink";
    }
    "bg-foreground/[0.03] text-muted-foreground"
}

fn note_of(environment: Environment) -> &'static str {
    if environment == Environment::Production {
        return "Every change reaches customers at once.";
    }
    "You can try anything here, customers see nothing."
}

fn is_guard_word(text: &str) -> bool {
    let typed = text.trim().to_lowercase();
    typed == GUARD_WORD
}

#[component]
fn GuardDialog(is_asking: RwSignal<bool>, on_confirm: Callback<()>) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let is_ready = Memo::new(move |_| typed.with(|text| is_guard_word(text)));
    let is_locked = Signal::derive(move || !is_ready.get());
    let follow_open = move |next: bool| {
        is_asking.set(next);
        typed.set(String::new());
    };
    let confirm = move || {
        typed.set(String::new());
        on_confirm.run(());
    };
    let follow_enter = move |event: ev::KeyboardEvent| {
        let wants_to_go = event.key() == "Enter";
        if wants_to_go && is_ready.get_untracked() {
            confirm();
        }
    };
    view! {
        <AlertDialog open=is_asking on_open_change=follow_open>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Open production"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "What you change there reaches real customers. Type production to go on."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <Input
                    attr:aria-label="Type production"
                    attr:placeholder=GUARD_WORD
                    attr:autocomplete="off"
                    value=typed
                    on_value_change=move |text: String| typed.set(text)
                    on:keydown=follow_enter
                />
                <AlertDialogFooter>
                    <AlertDialogCancel>"Stay here"</AlertDialogCancel>
                    <AlertDialogAction
                        variant=ButtonVariant::Destructive
                        disabled=is_locked
                        on_click=move |_: ev::MouseEvent| confirm()
                    >
                        "Open production"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

#[component]
pub fn WorkspaceSwitcher04() -> impl IntoView {
    let environment = RwSignal::new(Environment::Staging);
    let is_asking = RwSignal::new(false);
    let choose = move |value: String| {
        let next = Environment::parse(&value);
        let is_new = next != environment.get_untracked();
        let needs_guard = next == Environment::Production && is_new;
        if needs_guard {
            is_asking.set(true);
            return;
        }
        environment.set(next);
    };
    let confirm = Callback::new(move |()| {
        environment.set(Environment::Production);
        is_asking.set(false);
    });
    let value = Signal::derive(move || environment.get().label().to_string());
    let options = || {
        let options = Environment::ALL.into_iter().map(|option| {
            view! {
                <DropdownMenuRadioItem value=option.label() close_on_click=true class="h-11">
                    <span class=cn(&[DOT, option.dot()])></span>
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate font-medium">{option.label()}</span>
                        <span class="text-muted-foreground truncate text-xs">{option.hint()}</span>
                    </span>
                </DropdownMenuRadioItem>
            }
        });
        options.collect_view()
    };
    view! {
        <div class="flex w-full max-w-72 flex-col gap-2">
            <DropdownMenu>
                <DropdownMenuTrigger class=SWITCH_TRIGGER>
                    <span class=move || cn(&[DOT, environment.get().dot(), "mx-1"])></span>
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-[13px] font-medium">{move || value.get()}</span>
                        <span class="text-muted-foreground truncate text-xs">"Online store"</span>
                    </span>
                    <ChevronsUpDownIcon class=SWITCH_CHEVRON />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-72">
                    <DropdownMenuLabel>"Environment"</DropdownMenuLabel>
                    <DropdownMenuRadioGroup value=value on_value_change=choose>
                        {options()}
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <p role="status" class=move || cn(&[NOTE, note_look_of(environment.get())])>
                {move || note_of(environment.get())}
            </p>
            <GuardDialog is_asking=is_asking on_confirm=confirm />
        </div>
    }
}
