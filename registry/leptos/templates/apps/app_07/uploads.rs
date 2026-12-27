use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{IconProps, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::{Progress, ProgressLabel};

use super::model::{Cabinet, Upload, size_words_of};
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

fn upload_row(store: Store, id: u32) -> Option<impl IntoView> {
    let find = move |cabinet: &Cabinet| {
        let mut uploads = cabinet.uploads.iter();
        uploads.find(|upload| upload.id == id).cloned()
    };
    let upload = Memo::new(move |_| store.with(find));
    let first = upload.get_untracked()?;
    let state = move || upload.with(|upload| upload.as_ref().map(state_of));
    let share = Signal::derive(move || {
        let share = upload.with(|upload| upload.as_ref().map(|upload| upload.share));
        share.map(|share| share * 100.0)
    });
    let icon = icon_of(first.kind);
    let label = format!("Upload of {}", first.name);
    let cancel_label = format!("Cancel the upload of {}", first.name);
    Some(view! {
        <li class="flex items-center gap-2.5 py-1.5 [&>svg]:size-4 [&>svg]:shrink-0">
            {icon(IconProps::builder().build())}
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <div class="flex items-baseline justify-between gap-2 text-xs">
                    <span class="truncate font-medium">{first.name}</span>
                    <span class="text-muted-foreground shrink-0 tabular-nums">{state}</span>
                </div>
                <Progress value=share>
                    <ProgressLabel class="sr-only">{label}</ProgressLabel>
                </Progress>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=cancel_label
                on_click=move |_: ev::MouseEvent| act(store, |cabinet| cabinet.cancel_upload(id))
            >
                <XIcon />
            </Button>
        </li>
    })
}

#[component]
pub fn Uploads(store: Store) -> impl IntoView {
    let ids = Memo::new(move |_| {
        store.with(|cabinet| {
            let uploads = cabinet.uploads.iter();
            uploads.map(|upload| upload.id).collect::<Vec<u32>>()
        })
    });
    let title = move || {
        let files = count_of(ids.with(Vec::len), "file", None);
        format!("Uploading {files}")
    };
    view! {
        <Show when=move || ids.with(|ids| !ids.is_empty())>
            <section
                aria-label="Uploads"
                class="bg-popover hairline-ring ring-border absolute inset-x-3 bottom-3 z-10 flex flex-col rounded-xl p-3 shadow-lg shadow-black/8 transition-[opacity,translate] duration-200 starting:translate-y-2 starting:opacity-0 motion-reduce:starting:translate-y-0 @4xl:start-auto @4xl:w-80"
            >
                <h2 class="pb-1 text-[13px] font-medium">{title}</h2>
                <ul class="flex flex-col">
                    <For
                        each=move || ids.get()
                        key=|id| *id
                        children=move |id| upload_row(store, id)
                    />
                </ul>
            </section>
        </Show>
    }
}
