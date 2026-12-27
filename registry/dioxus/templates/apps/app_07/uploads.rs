use dioxus::prelude::*;
use ndekoui_dioxus::icons::{IconProps, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::{Progress, ProgressLabel};

use super::model::{Upload, size_words_of};
use super::parts::icon_of;
use super::store::{Store, act};

fn state_of(upload: &Upload) -> String {
    let size = size_words_of(upload.size);
    if upload.share == 0.0 {
        return format!("Waiting, {size}");
    }
    let percent = (upload.share * 100.0).round();
    format!("{percent}% of {size}")
}

#[component]
fn UploadRow(store: Store, upload: Upload) -> Element {
    let id = upload.id;
    rsx! {
        li { class: "flex items-center gap-2.5 py-1.5 [&>svg]:size-4 [&>svg]:shrink-0",
            {(icon_of(upload.kind))(IconProps::default())}
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                div { class: "flex items-baseline justify-between gap-2 text-xs",
                    span { class: "truncate font-medium", "{upload.name}" }
                    span { class: "text-muted-foreground shrink-0 tabular-nums", {state_of(&upload)} }
                }
                Progress { value: upload.share * 100.0,
                    ProgressLabel { class: "sr-only", "Upload of {upload.name}" }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Cancel the upload of {upload.name}",
                onclick: move |_| act(store, |cabinet| cabinet.cancel_upload(id)),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn Uploads(store: Store) -> Element {
    let uploads = store.read().uploads.clone();
    let title = count_of(uploads.len(), "file", None);
    rsx! {
        if !uploads.is_empty() {
            section {
                aria_label: "Uploads",
                class: "bg-popover hairline-ring ring-border absolute inset-x-3 bottom-3 z-10 flex flex-col rounded-xl p-3 shadow-lg shadow-black/8 transition-[opacity,translate] duration-200 starting:translate-y-2 starting:opacity-0 motion-reduce:starting:translate-y-0 @4xl:start-auto @4xl:w-80",
                h2 { class: "pb-1 text-[13px] font-medium", "Uploading {title}" }
                ul { class: "flex flex-col",
                    for upload in uploads {
                        UploadRow { key: "{upload.id}", store, upload }
                    }
                }
            }
        }
    }
}
