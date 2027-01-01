#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Point, Role, anchored, deferred};
pub use ndekoui_gpui::file_drop::FileData;
use ndekoui_gpui::file_drop::{FileDrop, FileInput, added_files, use_window_file_drop};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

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

const CONTENT_LAYER: usize = 51;

fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SETTLE_PRESENCE
}

fn content_look() -> Look {
    Look::new()
        .flex()
        .w(vw(100.0))
        .h(vh(100.0))
        .items_center()
        .justify_center()
        .p_6()
        .bg(theme().background.opacity(0.85))
        .pointer_events_none()
}

#[derive(Clone, Copy)]
pub struct FileUploadContext {
    file_drop: FileDrop,
    multiple: bool,
    disabled: bool,
}

impl FileUploadContext {
    pub fn is_dragging(&self) -> bool {
        self.file_drop.is_dragging()
    }

    pub fn open_picker(&self) {
        self.file_drop.open_picker();
    }

    pub fn multiple(&self) -> bool {
        self.multiple
    }

    pub fn disabled(&self) -> bool {
        self.disabled
    }
}

pub fn use_file_upload(window: &mut Window, cx: &mut App) -> FileUploadContext {
    try_use_context::<FileUploadContext>(window, cx)
        .expect("use_file_upload must be used within a FileUpload")
}

pub struct FileUpload {
    key: Key,
    on_files_added: Option<Callback<Vec<FileData>>>,
    multiple: bool,
    accept: Option<SharedString>,
    disabled: bool,
    children: Vec<AnyElement>,
}

component!(FileUpload);
ndekoui_gpui::default_new!(FileUpload);

impl FileUpload {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_files_added: None,
            multiple: true,
            accept: None,
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn on_files_added(mut self, on_files_added: impl Fn(Vec<FileData>) + 'static) -> Self {
        self.on_files_added = Some(Callback::new(on_files_added));
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn accept(mut self, accept: impl Into<SharedString>) -> Self {
        self.accept = Some(accept.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for FileUpload {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn over_window(content: impl IntoElement, layer: usize) -> impl IntoElement {
    let corner = Point::default();
    let placed = anchored().position(corner).child(content);
    deferred(placed).with_priority(layer)
}

impl RenderOnce for FileUpload {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let multiple = self.multiple;
        let disabled = self.disabled;
        let file_drop = use_window_file_drop(window, cx, disabled);
        let input = FileInput::new(file_drop)
            .multiple(multiple)
            .when_some(self.accept, FileInput::accept)
            .when_some(self.on_files_added, |input, on_files_added| {
                input.on_change(move |files| {
                    let added = added_files(files, multiple);
                    on_files_added.call(added);
                })
            });
        let context = FileUploadContext {
            file_drop,
            multiple,
            disabled,
        };
        let content = div().flex().flex_col().children(self.children).child(input);
        provide(context, content)
    }
}

pub struct FileUploadTrigger {
    key: Key,
    look: Look,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

component!(FileUploadTrigger);
ndekoui_gpui::default_new!(FileUploadTrigger);

impl FileUploadTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            aria_label: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

impl ParentElement for FileUploadTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FileUploadTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let upload = use_file_upload(window, cx);
        let is_enabled = !upload.disabled();
        div()
            .id("trigger")
            .role(Role::Button)
            .when_some(self.aria_label, |trigger, label| trigger.aria_label(label))
            .when(is_enabled, |trigger| {
                trigger
                    .tab_index(0)
                    .on_click(move |_, _, _| upload.open_picker())
            })
            .look(self.look)
            .data("disabled", upload.disabled())
            .children(self.children)
    }
}

pub struct FileUploadContent {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(FileUploadContent);
ndekoui_gpui::default_new!(FileUploadContent);

impl FileUploadContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for FileUploadContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FileUploadContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let upload = use_file_upload(window, cx);
        let motion = presence_of(use_prefers_reduced_motion(cx));
        let presence = use_presence(window, cx, upload.is_dragging(), motion);
        if !presence.is_mounted() {
            return div().into_any_element();
        }
        let content = div()
            .look(cn([content_look(), self.look, presence.look()]))
            .children(self.children);
        over_window(content, CONTENT_LAYER).into_any_element()
    }
}
