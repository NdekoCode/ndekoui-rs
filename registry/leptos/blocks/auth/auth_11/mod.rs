pub mod choice_select;
pub mod choices;
pub mod data;
pub mod logo_field;
pub mod parts;
pub mod rules;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, HouseIcon, PencilIcon};

use crate::components::ui::auth_card::{ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::Input;

use self::choice_select::ChoiceSelect;
use self::choices::{COLORS, ChoiceChips, ColorChoice};
use self::data::{
    ADDRESS_HOST, INDUSTRIES, PRODUCT_NAME, SAVE_MS, SIZES, address_problem_of, initial_of,
    is_taken, suggestion_of,
};
use self::logo_field::{LogoField, LogoTile};
use self::parts::{BrandLine, StepTitle, focus_problem, focus_title, use_delay};
use self::rules::{required_problem_of, slug_of};

const FORM: &str = "form";

const SAVED: &str = "saved";

#[component]
fn Row(label: &'static str, line: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="grid gap-3 py-5 sm:grid-cols-[13rem_minmax(0,1fr)] sm:gap-8">
            <div class="flex flex-col gap-0.5">
                <p class="text-[13px] font-medium">{label}</p>
                <p class="text-muted-foreground text-xs text-pretty">{line}</p>
            </div>
            <div class="min-w-0">{children()}</div>
        </div>
    }
}

#[component]
pub fn Auth11() -> impl IntoView {
    let step = RwSignal::new(FORM);
    let has_moved = RwSignal::new(false);
    let is_saving = RwSignal::new(false);
    let logo = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let address = RwSignal::new(String::new());
    let address_error = RwSignal::new(None::<String>);
    let is_address_own = RwSignal::new(false);
    let size = RwSignal::new(SIZES[1].to_string());
    let industry = RwSignal::new(INDUSTRIES[0].to_string());
    let color = RwSignal::new(COLORS[0].1.to_string());

    use_delay(is_saving, SAVE_MS, move || {
        is_saving.set(false);
        has_moved.set(true);
        step.set(SAVED);
    });

    let set_address = move |next: String| {
        let is_used = is_taken(&next);
        let problem = is_used.then(|| address_problem_of(&next)).flatten();
        address_error.set(problem);
        address.set(next);
    };

    let change_name = move |next: String| {
        if !is_address_own.get_untracked() {
            set_address(slug_of(&next));
        }
        name.set(next);
        name_error.set(None);
    };

    let change_address = move |next: String| {
        let cleaned: String = next
            .to_lowercase()
            .chars()
            .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
            .collect();
        is_address_own.set(!cleaned.is_empty());
        set_address(cleaned);
    };

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_saving.get_untracked() {
            return;
        }
        let name_problem =
            name.with_untracked(|text| required_problem_of(text, "Name your organisation"));
        let address_problem = address.with_untracked(|text| address_problem_of(text));
        let has_name_problem = name_problem.is_some();
        let has_address_problem = address_problem.is_some();
        name_error.set(name_problem);
        address_error.set(address_problem);
        if has_name_problem || has_address_problem {
            focus_problem();
            return;
        }
        is_saving.set(true);
    };

    let is_address_taken = Memo::new(move |_| address.with(|address| is_taken(address)));
    let is_address_free = Memo::new(move |_| {
        let is_empty = address.with(String::is_empty);
        !is_empty && !is_address_taken.get()
    });
    let has_name_error = Signal::derive(move || name_error.with(Option::is_some));
    let has_address_error = Signal::derive(move || address_error.with(Option::is_some));
    let initial = Signal::derive(move || name.with(|name| initial_of(name)));

    let use_suggestion = move |_: ev::MouseEvent| {
        let suggestion = address.with_untracked(|address| suggestion_of(address));
        is_address_own.set(true);
        set_address(suggestion);
        focus_title();
    };
    let suggestion_view = move || {
        is_address_taken.get().then(|| {
            let suggestion = move || {
                let suggestion = address.with(|address| suggestion_of(address));
                format!("Use {suggestion}")
            };
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Link
                    class="mt-1 h-auto w-fit px-0 text-xs"
                    on_click=use_suggestion
                >
                    {suggestion}
                </Button>
            }
        })
    };
    let free_view = move || {
        is_address_free.get().then(|| {
            view! {
                <p
                    aria-live="polite"
                    class="text-success-foreground flex items-center gap-1 pt-1.5 text-xs"
                >
                    <CheckIcon class="size-3.5" />
                    "This address is free"
                </p>
            }
        })
    };

    let form_step = move || {
        let takes_focus = has_moved.get_untracked();
        view! {
            <StepTitle title="Tell us about your organisation" takes_focus=takes_focus>
                "People you invite see this when they join."
            </StepTitle>
            <form novalidate=true on:submit=submit class="flex flex-col gap-6">
                <div class="bg-card hairline-ring ring-border hairline-divide-y divide-border rounded-xl px-5">
                    <Row label="Logo" line="Shown in the menu and on invitations.">
                        <LogoField initial=initial color=color preview=logo />
                    </Row>
                    <Row label="Name" line="The name people know you by.">
                        <Field invalid=has_name_error class="gap-0">
                            <Input
                                attr:aria-label="Organisation name"
                                attr:autocomplete="organization"
                                attr:placeholder="Tidewater"
                                attr:readonly=move || is_saving.get()
                                value=name
                                on_value_change=change_name
                            />
                            <ErrorPresence error=name_error />
                        </Field>
                    </Row>
                    <Row
                        label="Address"
                        line="Where your team signs in. Letters, digits and hyphens."
                    >
                        <Field invalid=has_address_error class="gap-0">
                            <div class="flex items-center gap-2">
                                <Input
                                    attr:aria-label="Organisation address"
                                    attr:autocomplete="off"
                                    attr:autocapitalize="none"
                                    attr:spellcheck="false"
                                    attr:readonly=move || is_saving.get()
                                    value=address
                                    on_value_change=change_address
                                    class="min-w-0 flex-1"
                                />
                                <span class="text-muted-foreground shrink-0 text-xs">
                                    {format!(".{ADDRESS_HOST}")}
                                </span>
                            </div>
                            <ErrorPresence error=address_error />
                            {suggestion_view}
                            {free_view}
                        </Field>
                    </Row>
                    <Row label="Size" line="Sets sensible limits for a start.">
                        <ChoiceChips
                            label="How many people work here?"
                            options=&SIZES
                            value=size
                        />
                    </Row>
                    <Row label="Field of work" line="Picks the first templates you see.">
                        <ChoiceSelect
                            label="Field of work"
                            options=&INDUSTRIES
                            value=industry
                            on_change=move |next: String| industry.set(next)
                            class="sm:max-w-64"
                        />
                    </Row>
                    <Row label="Colour" line="Used behind the logo.">
                        <ColorChoice label="Pick one" value=color />
                    </Row>
                </div>
                <SubmitButton
                    label="Save and continue"
                    working_label="Saving"
                    is_working=is_saving
                    class="sm:ml-auto sm:w-48"
                />
            </form>
        }
    };

    let saved_step = move || {
        let title = name.with_untracked(|name| format!("{} is saved", name.trim()));
        let full_address = format!("{}.{ADDRESS_HOST}", address.get_untracked());
        let details = format!("{}, {}", size.get_untracked(), industry.get_untracked());
        view! {
            <div class="bg-card hairline-ring ring-border mx-auto flex w-full max-w-sm flex-col items-center gap-5 rounded-xl p-8 text-center">
                <LogoTile initial=initial color=color preview=logo />
                <StepTitle title=title takes_focus=true>
                    <p class="break-all">{full_address}</p>
                    <p>{details}</p>
                </StepTitle>
                <p class="text-muted-foreground text-xs">
                    "Next you invite the people you work with."
                </p>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=move |_: ev::MouseEvent| step.set(FORM)
                >
                    <PencilIcon />
                    "Edit details"
                </Button>
            </div>
        }
    };

    let shown_step = move || {
        let is_form = step.get() == FORM;
        if is_form {
            return form_step().into_any();
        }
        saved_step().into_any()
    };

    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-8 px-4 py-6 sm:px-8"
        >
            <header class="mx-auto flex w-full max-w-3xl items-center justify-between gap-4">
                <BrandLine name=PRODUCT_NAME>
                    <HouseIcon class="size-4" />
                </BrandLine>
                <p class="text-muted-foreground text-xs tabular-nums">
                    "Step 2 of 3, your organisation"
                </p>
            </header>
            <main class="relative mx-auto flex w-full max-w-3xl flex-1 flex-col justify-center">
                <StepSwap step_key=step>{shown_step}</StepSwap>
            </main>
        </div>
    }
}
