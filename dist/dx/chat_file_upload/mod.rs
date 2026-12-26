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

fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SETTLE_PRESENCE
}

#[derive(Clone, Copy, PartialEq)]
struct UploadSettings {
    multiple: bool,
    disabled: bool,
}

#[derive(Clone, Copy)]
pub struct FileUploadContext {
    file_drop: FileDrop,
    settings: Memo<UploadSettings>,
}

impl FileUploadContext {
    pub fn is_dragging(&self) -> bool {
        self.file_drop.is_dragging()
    }

    pub fn open_picker(&self) {
        self.file_drop.open_picker();
    }

    pub fn multiple(&self) -> bool {
        self.settings.read().multiple
    }

    pub fn disabled(&self) -> bool {
        self.settings.read().disabled
    }
}

pub fn use_file_upload() -> FileUploadContext {
    try_use_context::<FileUploadContext>()
        .expect("use_file_upload must be used within a FileUpload")
}

#[component]
pub fn FileUpload(
    on_files_added: EventHandler<Vec<FileData>>,
    #[props(default = true)] multiple: bool,
    #[props(into)] accept: Option<String>,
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

#[component]
pub fn FileUploadTrigger(
    #[props(into)] class: Option<String>,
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
