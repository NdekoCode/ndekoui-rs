// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! Files for a chat: a trigger that opens the browser's file picker, and a
//! layer that covers the page while files are dragged over it. A drop
//! anywhere on the window adds them, not only on the upload's children.
#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::button::Button as ButtonPrimitive;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::file_drop::{FileData, FileDrop, added_files, use_window_file_drop};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// The choices of an upload that its parts read.
#[derive(Clone, Copy, PartialEq)]
struct UploadSettings {
    multiple: bool,
    disabled: bool,
}

/// What the parts of an upload share, as `useFileUpload` gives it.
#[derive(Clone, Copy)]
pub struct FileUploadContext {
    file_drop: FileDrop,
    settings: Memo<UploadSettings>,
}

impl FileUploadContext {
    /// Whether files are dragged over the page.
    pub fn is_dragging(&self) -> bool {
        self.file_drop.is_dragging()
    }

    /// Opens the browser's file picker.
    pub fn open_picker(&self) {
        self.file_drop.open_picker();
    }

    /// Whether the upload takes more than one file.
    pub fn multiple(&self) -> bool {
        self.settings.read().multiple
    }

    /// Whether the upload takes no files.
    pub fn disabled(&self) -> bool {
        self.settings.read().disabled
    }
}

/// The upload the calling part is drawn in, as `useFileUpload`.
pub fn use_file_upload() -> FileUploadContext {
    try_use_context::<FileUploadContext>()
        .expect("use_file_upload must be used within a FileUpload")
}

/// Takes the files a reader picks with the trigger or drops anywhere on the
/// window, and hands them to `on_files_added`.
#[component]
pub fn FileUpload(
    /// Gets the files of each pick or drop.
    on_files_added: EventHandler<Vec<FileData>>,
    /// Whether a pick or a drop adds every file, or the first alone.
    #[props(default = true)]
    multiple: bool,
    /// The kinds of file the picker offers, as the input's `accept`.
    #[props(into)]
    accept: Option<String>,
    #[props(default)] disabled: bool,
    children: Element,
) -> Element {
    let file_drop = use_window_file_drop(disabled);
    let settings = use_memo(use_reactive(
        (&multiple, &disabled),
        |(multiple, disabled)| UploadSettings { multiple, disabled },
    ));
    use_context_provider(|| FileUploadContext {
        file_drop,
        settings,
    });
    // A drop reaches the input as a pick, so both add their files here.
    let pick_files = move |event: FormEvent| {
        let files = event.files();
        if files.is_empty() {
            return;
        }
        let added = added_files(files, multiple);
        on_files_added.call(added);
        file_drop.clear_input();
    };

    rsx! {
        input {
            r#type: "file",
            tabindex: "-1",
            aria_hidden: "true",
            class: "hidden",
            multiple,
            accept,
            disabled,
            "data-ndekoui-file-input": file_drop.input_mark(),
            onmounted: move |event| file_drop.on_mounted(event),
            onchange: pick_files,
        }
        {children}
    }
}

/// Opens the file picker. It is a Base UI button, as
/// `render={<Button />}` draws it; `class` gives it a button's look. Its
/// other attributes land on the button.
#[component]
pub fn FileUploadTrigger(
    /// The trigger's classes, such as a button's look.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let upload = use_file_upload();
    let disabled = upload.disabled();
    let open_picker = move |_: MouseEvent| upload.open_picker();

    rsx! {
        ButtonPrimitive {
            r#type: "button",
            class,
            disabled,
            onclick: open_picker,
            attributes,
            "data-slot": "file-upload-trigger",
            {children}
        }
    }
}

/// The layer that covers the page while files are dragged over it. Dioxus
/// draws it in place until its portal comes; it covers the window all the
/// same. It shows nothing on the server.
#[component]
pub fn FileUploadContent(#[props(into)] class: Option<String>, children: Element) -> Element {
    let upload = use_file_upload();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = presence_of(should_reduce_motion());
    let is_dragging = upload.is_dragging();
    let is_disabled = upload.disabled();
    let is_shown = is_dragging && !is_disabled;
    let presence = use_presence(is_shown, motion);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTENT, &caller_classes]);

    rsx! {
        if presence.is_mounted() {
            div {
                "data-slot": "file-upload-content",
                class: classes,
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                {children}
            }
        }
    }
}
