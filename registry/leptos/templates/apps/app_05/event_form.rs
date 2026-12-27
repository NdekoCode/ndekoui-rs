use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;

use super::data::CALENDARS;
use super::dates::long_date_of;
use super::dom::hold_typing;
use super::model::Draft;
use super::store::{Store, act};
use super::time_grid::calendar_dot_of;

const LABEL: &str = "text-[13px] font-medium";

const CHOICE: &str = "bg-foreground/[0.04] hover:bg-foreground/[0.07] has-checked:bg-primary/10 has-checked:text-primary-ink has-focus-visible:ring-ring/40 flex h-8 cursor-pointer items-center gap-2 rounded-md px-2.5 text-[13px] transition-colors duration-150 has-focus-visible:ring-[3px]";

fn heading_of(draft: &Draft) -> &'static str {
    match draft.id {
        Some(_) => "Edit event",
        None => "New event",
    }
}

fn text_of(store: Store, read: fn(&Draft) -> &str) -> Signal<String> {
    Signal::derive(move || {
        let text = store.with(|agenda| agenda.draft.as_ref().map(|draft| read(draft).to_string()));
        text.unwrap_or_default()
    })
}

fn write(store: Store, change: fn(&mut Draft, String), text: String) {
    act(store, |agenda| {
        agenda.change_draft(|draft| change(draft, text));
    });
}

#[component]
fn Problem(text: Memo<Option<&'static str>>) -> impl IntoView {
    let alert = move || {
        let text = text.get()?;
        Some(view! {
            <p role="alert" class="text-destructive-ink text-xs">
                {text}
            </p>
        })
    };
    view! { {alert} }
}

#[component]
fn DayField(store: Store) -> impl IntoView {
    let day = move || {
        let day = store.with(|agenda| agenda.draft.as_ref().map(|draft| draft.day));
        day.map(long_date_of)
    };
    let step = move |by: i32| {
        act(store, |agenda| agenda.change_draft(|draft| draft.day += by));
    };
    view! {
        <div role="group" aria-label="Day" class="flex flex-col gap-1.5">
            <span class=LABEL>"Day"</span>
            <div class="bg-foreground/[0.04] flex h-9 items-center justify-between rounded-md px-0.5">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="One day earlier"
                    on_click=move |_: ev::MouseEvent| step(-1)
                >
                    <ChevronLeftIcon />
                </Button>
                <span aria-live="polite" class="truncate text-[13px] tabular-nums">
                    {day}
                </span>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="One day later"
                    on_click=move |_: ev::MouseEvent| step(1)
                >
                    <ChevronRightIcon />
                </Button>
            </div>
        </div>
    }
}

fn calendar_choice(store: Store, index: usize) -> impl IntoView {
    let calendar = CALENDARS[index];
    let is_chosen = move || {
        store.with(|agenda| {
            agenda
                .draft
                .as_ref()
                .is_some_and(|draft| draft.calendar == index)
        })
    };
    let choose = move |_| {
        act(store, |agenda| {
            agenda.change_draft(|draft| draft.calendar = index);
        });
    };
    view! {
        <label class=CHOICE>
            <input
                type="radio"
                name="event-calendar"
                class="sr-only"
                prop:checked=is_chosen
                on:change=choose
            />
            <span
                aria-hidden="true"
                class="size-2 rounded-full"
                style=calendar_dot_of(index)
            ></span>
            {calendar.name}
        </label>
    }
}

#[component]
fn CalendarField(store: Store) -> impl IntoView {
    let choices = (0..CALENDARS.len()).map(|index| calendar_choice(store, index));
    let choices = choices.collect_view();
    view! {
        <fieldset class="flex flex-col gap-1.5">
            <legend class=cn(&[LABEL, "mb-1.5"])>"Calendar"</legend>
            <div class="flex flex-wrap gap-1.5">{choices}</div>
        </fieldset>
    }
}

#[component]
fn Fields(store: Store) -> impl IntoView {
    let title_problem = Memo::new(move |_| {
        store.with(|agenda| {
            let draft = agenda.draft.as_ref()?;
            draft.title_problem().filter(|_| draft.has_tried)
        })
    });
    let time_problem = Memo::new(move |_| {
        store.with(|agenda| {
            let draft = agenda.draft.as_ref()?;
            draft.time_problem().filter(|_| draft.has_tried)
        })
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        act(store, |agenda| {
            agenda.save();
        });
    };
    let title = text_of(store, |draft| &draft.title);
    let start = text_of(store, |draft| &draft.start);
    let end = text_of(store, |draft| &draft.end);
    let place = text_of(store, |draft| &draft.place);
    view! {
        <form
            novalidate=true
            class="flex flex-col gap-4"
            on:submit=submit
            on:keydown=move |event: ev::KeyboardEvent| hold_typing(&event)
        >
            <label class="flex flex-col gap-1.5">
                <span class=LABEL>"Title"</span>
                <Input
                    attr:data-event-title="true"
                    attr:aria-invalid=move || title_problem.get().is_some().to_string()
                    attr:placeholder="What is happening?"
                    value=title
                    on_value_change=move |text: String| {
                        write(store, |draft, text| draft.title = text, text);
                    }
                />
                <Problem text=title_problem />
            </label>
            <DayField store=store />
            <div class="flex flex-col gap-1.5">
                <div class="grid grid-cols-2 gap-3">
                    <label class="flex flex-col gap-1.5">
                        <span class=LABEL>"Starts"</span>
                        <Input
                            attr:r#type="time"
                            attr:step="900"
                            attr:aria-invalid=move || time_problem.get().is_some().to_string()
                            value=start
                            on_value_change=move |text: String| {
                                write(store, |draft, text| draft.start = text, text);
                            }
                        />
                    </label>
                    <label class="flex flex-col gap-1.5">
                        <span class=LABEL>"Ends"</span>
                        <Input
                            attr:r#type="time"
                            attr:step="900"
                            attr:aria-invalid=move || time_problem.get().is_some().to_string()
                            value=end
                            on_value_change=move |text: String| {
                                write(store, |draft, text| draft.end = text, text);
                            }
                        />
                    </label>
                </div>
                <Problem text=time_problem />
            </div>
            <label class="flex flex-col gap-1.5">
                <span class=LABEL>"Place"</span>
                <Input
                    attr:placeholder="Room, address or call"
                    value=place
                    on_value_change=move |text: String| {
                        write(store, |draft, text| draft.place = text, text);
                    }
                />
            </label>
            <CalendarField store=store />
            <div class="flex justify-end gap-2 pt-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    on_click=move |_: ev::MouseEvent| {
                        act(store, |agenda| agenda.is_writing = false);
                    }
                >
                    "Cancel"
                </Button>
                <Button r#type="submit">"Save event"</Button>
            </div>
        </form>
    }
}

#[component]
pub fn EventForm(store: Store) -> impl IntoView {
    let is_open = Memo::new(move |_| store.with(|agenda| agenda.is_writing));
    let heading = move || store.with(|agenda| agenda.draft.as_ref().map(heading_of));
    let change = move |is_open: bool| act(store, |agenda| agenda.is_writing = is_open);
    view! {
        <Dialog open=is_open on_open_change=change>
            <DialogContent class="sm:max-w-md">
                <div class="flex flex-col gap-5">
                    <DialogHeader>
                        <DialogTitle>{heading}</DialogTitle>
                        <DialogDescription>"The day runs from 07:00 to 21:00."</DialogDescription>
                    </DialogHeader>
                    <Fields store=store />
                </div>
            </DialogContent>
        </Dialog>
    }
}
