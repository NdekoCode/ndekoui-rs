pub mod choice_menu;
pub mod model;
pub mod picture;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ClockIcon;
use ndekoui_leptos::toast::{self, ToastOptions};
use ndekoui_leptos::use_id;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar_art::AvatarArt;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;

use self::choice_menu::{Choice, ChoiceMenu};
use self::model::{BIO_LIMIT, Editor, ZONES};
use self::picture::Picture;

const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn zone_choices() -> Vec<Choice> {
    let zones = ZONES.iter();
    zones.map(|(id, label)| Choice::new(id, label)).collect()
}

#[component]
fn Details(editor: RwSignal<Editor>) -> impl IntoView {
    let name = Signal::derive(move || editor.with(|editor| editor.draft.name.clone()));
    let role = Signal::derive(move || editor.with(|editor| editor.draft.role.clone()));
    let bio = Signal::derive(move || editor.with(|editor| editor.draft.bio.clone()));
    let zone = Signal::derive(move || editor.with(|editor| editor.draft.zone.clone()));
    let zones = Signal::derive(zone_choices);
    let name_error = Signal::derive(move || editor.with(|editor| editor.name_error.clone()));
    let has_name_error = Signal::derive(move || name_error.get().is_some());
    let bio_error = Signal::derive(move || editor.with(|editor| editor.bio_error.clone()));
    let has_bio_error = Signal::derive(move || bio_error.get().is_some());
    let bio_id = use_id();
    let bio_label_for = bio_id.clone();
    let bio_invalid = move || has_bio_error.get().to_string();
    let length = move || editor.with(|editor| editor.draft.bio_length());
    let change_zone = Callback::new(move |id: String| {
        editor.update(|editor| editor.draft.zone = id);
    });
    view! {
        <section class="flex flex-col gap-4">
            <div class="grid gap-4 @lg:grid-cols-2">
                <Field invalid=has_name_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Name"</FieldLabel>
                    <Input
                        value=name
                        attr:autocomplete="name"
                        on_value_change=move |text: String| {
                            editor.update(|editor| editor.change_name(text));
                        }
                    />
                    <ErrorPresence error=name_error />
                </Field>
                <Field class="gap-0">
                    <FieldLabel class="mb-1.5">"Role"</FieldLabel>
                    <Input
                        value=role
                        attr:placeholder="What you do here"
                        on_value_change=move |text: String| {
                            editor.update(|editor| editor.draft.role = text);
                        }
                    />
                </Field>
            </div>
            <Field invalid=has_bio_error class="gap-0">
                <div class="mb-1.5 flex items-baseline justify-between gap-2">
                    <Label attr:r#for=bio_label_for>"About you"</Label>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {length} " of " {BIO_LIMIT}
                    </span>
                </div>
                <Textarea
                    value=bio
                    attr:id=bio_id
                    attr:aria-invalid=bio_invalid
                    attr:rows="3"
                    on_value_change=move |text: String| {
                        editor.update(|editor| editor.change_bio(text));
                    }
                />
                <ErrorPresence error=bio_error />
            </Field>
            <div class="flex flex-col gap-1.5">
                <p class="text-[13px] font-medium">"Time zone"</p>
                <ChoiceMenu
                    label="Time zone"
                    value=zone
                    choices=zones
                    on_change=change_zone
                    class="w-full @lg:w-64"
                />
            </div>
        </section>
    }
}

#[component]
fn Preview(editor: RwSignal<Editor>) -> impl IntoView {
    let options = Signal::derive(move || editor.with(|editor| editor.draft.art()));
    let name = move || editor.with(|editor| editor.draft.name.clone());
    let role = move || editor.with(|editor| editor.draft.role.clone());
    let bio = move || editor.with(|editor| editor.draft.bio.clone());
    let zone = move || editor.with(|editor| editor.draft.zone_label());
    view! {
        <aside class="flex flex-col gap-2 @3xl:sticky @3xl:top-8">
            <p class="text-muted-foreground px-1 text-xs">"What your team sees"</p>
            <div class=cn(&[CARD, "flex flex-col items-center gap-3 px-5 py-6 text-center"])>
                <AvatarArt options=options class="size-24" />
                <div class="min-w-0 max-w-full">
                    <p class="truncate text-base font-semibold">{name}</p>
                    <p class="text-muted-foreground truncate text-[13px]">{role}</p>
                </div>
                <p class="text-[13px] leading-relaxed wrap-anywhere text-pretty">{bio}</p>
                <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    <ClockIcon class="size-3.5" />
                    {zone}
                </p>
            </div>
        </aside>
    }
}

#[component]
pub fn Settings08() -> impl IntoView {
    let editor = RwSignal::new(Editor::new());
    let is_unchanged = Signal::derive(move || !editor.with(Editor::is_changed));
    let message = Signal::derive(move || editor.with(|editor| editor.spoken.clone()));
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let is_saved = editor.try_update(Editor::save);
        if is_saved == Some(true) {
            toast::success("Profile saved", ToastOptions::new());
        }
    };
    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full px-4 py-8">
            <form novalidate=true on:submit=save class="mx-auto flex max-w-4xl flex-col gap-6">
                <header class="flex flex-wrap items-center justify-between gap-3">
                    <div class="min-w-0">
                        <h1 class="text-xl font-semibold">"Profile"</h1>
                        <p class="text-muted-foreground text-[13px]">
                            "How the rest of Saltbox Maps sees you."
                        </p>
                    </div>
                    <div class="flex gap-2">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            disabled=is_unchanged
                            on_click=move |_| editor.update(Editor::discard)
                        >
                            "Discard"
                        </Button>
                        <Button r#type="submit" disabled=is_unchanged>
                            "Save profile"
                        </Button>
                    </div>
                </header>
                <div class="grid grid-cols-1 items-start gap-6 @3xl:grid-cols-[minmax(0,1fr)_17rem]">
                    <div class=cn(&[CARD, "flex min-w-0 flex-col gap-8 p-5"])>
                        <Picture editor=editor />
                        <Details editor=editor />
                    </div>
                    <Preview editor=editor />
                </div>
            </form>
            <LiveRegion message=message />
        </div>
    }
}
