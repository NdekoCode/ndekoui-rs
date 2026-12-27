pub mod choice_menu;
pub mod model;
pub mod picture;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ClockIcon;
use ndekoui_dioxus::toast::{self, ToastOptions};
use ndekoui_dioxus::use_id;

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
fn Details(editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let draft = editor.read().draft.clone();
    let name_error = editor.read().name_error.clone();
    let bio_error = editor.read().bio_error.clone();
    let length = draft.bio_length();
    let has_bio_error = bio_error.is_some();
    let bio_id = use_id();
    rsx! {
        section { class: "flex flex-col gap-4",
            div { class: "grid gap-4 @lg:grid-cols-2",
                Field { invalid: name_error.is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Name" }
                    Input {
                        value: draft.name,
                        autocomplete: "name",
                        on_value_change: move |text: String| editor.write().change_name(text),
                    }
                    ErrorPresence { error: name_error }
                }
                Field { class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Role" }
                    Input {
                        value: draft.role,
                        placeholder: "What you do here",
                        on_value_change: move |text: String| editor.write().draft.role = text,
                    }
                }
            }
            Field { invalid: has_bio_error, class: "gap-0",
                div { class: "mb-1.5 flex items-baseline justify-between gap-2",
                    Label { r#for: "{bio_id}", "About you" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{length} of {BIO_LIMIT}" }
                }
                Textarea {
                    value: draft.bio,
                    id: "{bio_id}",
                    aria_invalid: "{has_bio_error}",
                    rows: "3",
                    on_value_change: move |text: String| editor.write().change_bio(text),
                }
                ErrorPresence { error: bio_error }
            }
            div { class: "flex flex-col gap-1.5",
                p { class: "text-[13px] font-medium", "Time zone" }
                ChoiceMenu {
                    label: "Time zone",
                    value: draft.zone,
                    choices: zone_choices(),
                    on_change: move |id: String| editor.write().draft.zone = id,
                    class: "w-full @lg:w-64",
                }
            }
        }
    }
}

#[component]
fn Preview(editor: Signal<Editor>) -> Element {
    let draft = editor.read().draft.clone();
    rsx! {
        aside { class: "flex flex-col gap-2 @3xl:sticky @3xl:top-8",
            p { class: "text-muted-foreground px-1 text-xs", "What your team sees" }
            div { class: "{CARD} flex flex-col items-center gap-3 px-5 py-6 text-center",
                AvatarArt { options: draft.art(), class: "size-24" }
                div { class: "min-w-0 max-w-full",
                    p { class: "truncate text-base font-semibold", "{draft.name}" }
                    p { class: "text-muted-foreground truncate text-[13px]", "{draft.role}" }
                }
                p { class: "text-[13px] leading-relaxed wrap-anywhere text-pretty", "{draft.bio}" }
                p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    ClockIcon { class: "size-3.5" }
                    "{draft.zone_label()}"
                }
            }
        }
    }
}

#[component]
pub fn Settings08() -> Element {
    let mut editor = use_signal(Editor::new);
    let is_changed = editor.read().is_changed();
    let message = editor.read().spoken.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let is_saved = editor.write().save();
        if is_saved {
            toast::success("Profile saved", ToastOptions::new());
        }
    };
    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full px-4 py-8",
            form { novalidate: true, onsubmit: save, class: "mx-auto flex max-w-4xl flex-col gap-6",
                header { class: "flex flex-wrap items-center justify-between gap-3",
                    div { class: "min-w-0",
                        h1 { class: "text-xl font-semibold", "Profile" }
                        p { class: "text-muted-foreground text-[13px]", "How the rest of Saltbox Maps sees you." }
                    }
                    div { class: "flex gap-2",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            disabled: !is_changed,
                            onclick: move |_| editor.write().discard(),
                            "Discard"
                        }
                        Button { r#type: "submit", disabled: !is_changed, "Save profile" }
                    }
                }
                div { class: "grid grid-cols-1 items-start gap-6 @3xl:grid-cols-[minmax(0,1fr)_17rem]",
                    div { class: "{CARD} flex min-w-0 flex-col gap-8 p-5",
                        Picture { editor }
                        Details { editor }
                    }
                    Preview { editor }
                }
            }
            LiveRegion { message }
        }
    }
}
