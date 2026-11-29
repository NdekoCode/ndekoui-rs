// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! Files for a chat: a trigger that opens the browser's file picker, and a
//! layer that covers the page while files are dragged over it. A drop
//! anywhere on the window adds them, not only on the upload's children.
#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::button::Button as ButtonPrimitive;
use ndekoui_leptos::cn;
use ndekoui_leptos::file_drop::{File, added_files, take_picked_files, use_window_file_drop};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::portal::Portal;
use ndekoui_leptos::use_prefers_reduced_motion;

const CONTENT: &str =
    "bg-background/85 pointer-events-none fixed inset-0 z-50 flex items-center justify-center p-6";

const EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.15, EASE);

const EXIT: Transition = Transition::tween(0.1, EASE);

const SETTLE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    ..Target::NONE
};

const SETTLE_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SETTLE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SETTLE_HIDDEN,
    animate: SETTLE_SHOWN,
    exit: SETTLE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

/// The layer settles in from a hair smaller; with reduced motion it only
/// fades.
fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SETTLE_PRESENCE
}

/// What the parts of an upload share, as `useFileUpload` gives it.
#[derive(Clone, Copy)]
pub struct FileUploadContext {
    /// Whether files are dragged over the page.
    pub is_dragging: Signal<bool>,
    /// Whether the upload takes more than one file.
    pub multiple: Signal<bool>,
    /// Whether the upload takes no files.
    pub disabled: Signal<bool>,
    input: NodeRef<html::Input>,
}

impl FileUploadContext {
    /// Opens the browser's file picker.
    pub fn open_picker(&self) {
        let Some(input) = self.input.get_untracked() else {
            return;
        };
        input.click();
    }
}

/// The upload the calling part is drawn in, as `useFileUpload`.
pub fn use_file_upload() -> FileUploadContext {
    use_context::<FileUploadContext>().expect("use_file_upload must be used within a FileUpload")
}

/// Takes the files a reader picks with the trigger or drops anywhere on the
/// window, and hands them to `on_files_added`.
#[component]
pub fn FileUpload(
    /// Gets the files of each pick or drop.
    #[prop(into)]
    on_files_added: Callback<Vec<File>>,
    /// Whether a pick or a drop adds every file, or the first alone.
    #[prop(into, default = true.into())]
    multiple: Signal<bool>,
    /// The kinds of file the picker offers, as the input's `accept`.
    #[prop(into, optional)]
    accept: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let input = NodeRef::<html::Input>::new();
    let add_files = move |files: Vec<File>| {
        let takes_many = multiple.get_untracked();
        let added = added_files(files, takes_many);
        on_files_added.run(added);
    };
    let is_dragging = use_window_file_drop(disabled, Callback::new(add_files));
    let context = FileUploadContext {
        is_dragging,
        multiple,
        disabled,
        input,
    };
    let pick_files = move |event: ev::Event| {
        let files = take_picked_files(&event);
        if files.is_empty() {
            return;
        }
        add_files(files);
    };

    view! {
        <input
            node_ref=input
            type="file"
            tabindex="-1"
            aria-hidden="true"
            class="hidden"
            multiple=multiple
            accept=move || accept.get()
            disabled=disabled
            on:change=pick_files
        />
        <Provider value=context>{children()}</Provider>
    }
}

/// Opens the file picker. It is a Base UI button, as
/// `render={<Button />}` draws it; `class` gives it a button's look.
#[component]
pub fn FileUploadTrigger(
    /// The trigger's classes, such as a button's look.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let upload = use_file_upload();
    let open_picker = move |_: ev::MouseEvent| upload.open_picker();

    view! {
        <ButtonPrimitive
            r#type="button"
            class=class
            disabled=upload.disabled
            on_click=open_picker
            attr:data-slot="file-upload-trigger"
        >
            {children()}
        </ButtonPrimitive>
    }
}

/// The layer that covers the page while files are dragged over it, drawn
/// at the end of `<body>`. It shows nothing on the server.
#[component]
pub fn FileUploadContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let upload = use_file_upload();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || presence_of(should_reduce_motion.get()));
    let is_shown = Signal::derive(move || {
        let is_dragging = upload.is_dragging.get();
        let is_disabled = upload.disabled.get();
        is_dragging && !is_disabled
    });
    let presence = use_presence(is_shown, motion);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTENT, &caller_classes])
    };
    let children = StoredValue::new(children);

    view! {
        <Show when=move || presence.is_mounted()>
            <Portal>
                <div
                    data-slot="file-upload-content"
                    class=classes
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    {children.read_value()()}
                </div>
            </Portal>
        </Show>
    }
}
