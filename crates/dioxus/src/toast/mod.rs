//! Toasts, as the `sonner` package 2.0.8 shows them, for Dioxus. `success`,
//! `error`, `message` and the other calls add a toast to every [`Toaster`]
//! of the page, which stacks its toasts at a corner of the page, opens the
//! stack on hover or with alt+T, closes each toast after its time unless the
//! stack is open, and lets a swipe dismiss one.
//!
//! ```ignore
//! use ndekoui_dioxus::toast::{self, Toaster, ToastOptions};
//!
//! rsx! { Toaster {} }
//! toast::success("Changes saved", ToastOptions::new().description("Up to date."));
//! ```
//!
//! sonner's own icons, spinner and close glyph are not drawn: pass `icons`
//! for the kinds of toast you show, as ndekoui's `Toaster` does. The rules
//! for sonner's own look are left out of the stylesheet the stack adds, so
//! give the toasts classes. The rules live in `ndekoui_core::toast`.
//!
//! Dioxus desktop and mobile run Rust outside the webview, so scripts on the
//! page do what needs the page itself. `toaster.js` adds the stylesheet,
//! hears the hotkey, gives the focus back, and sends the presses on a list,
//! the selection, the system's scheme and the page's direction. `toast.js`
//! measures a toast and keeps the pointer on what a press on it started.
//! The region carries its `data-ndekoui-toaster` mark once it has mounted,
//! and each toast its `data-ndekoui-toast` mark, so the scripts find them.

mod item;
mod store;
mod toaster;

use std::rc::Rc;

use dioxus::prelude::*;

pub use ndekoui_core::toast::{
    SwipeDirections, ToastClassNames, ToastDefaults, ToastId, ToastPosition, ToastType, ToasterDir,
    ToasterTheme, ViewportOffset,
};
pub use store::{
    custom, dismiss, dismiss_all, error, info, loading, message, promise, success, warning,
};
pub use toaster::{ToastIcons, Toaster};

/// A view a toast draws anew each time it draws it.
pub type ToastView = Rc<dyn Fn() -> Element>;

/// What a toast's title or description shows: text, or a view.
#[derive(Clone)]
pub enum ToastContent {
    Text(String),
    View(ToastView),
}

impl ToastContent {
    /// A view, such as `ToastContent::view(|| rsx! { MorphText { text: "Ready" } })`.
    pub fn view(view: impl Fn() -> Element + 'static) -> Self {
        Self::View(Rc::new(view))
    }

    fn render(&self) -> Element {
        match self {
            Self::Text(text) => rsx! { "{text}" },
            Self::View(view) => view(),
        }
    }
}

impl From<&str> for ToastContent {
    fn from(text: &str) -> Self {
        Self::Text(text.to_string())
    }
}

impl From<String> for ToastContent {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// What a toast's action or cancel button runs when pressed.
pub type ToastClick = Rc<dyn Fn(&MouseEvent)>;

/// What runs when a toast is dismissed or closes on its own: it receives
/// the toast's id.
pub type ToastCallback = Rc<dyn Fn(&ToastId)>;

/// A toast's action or cancel button: its label and what it runs. The
/// toast closes after an action, unless it calls `prevent_default`.
#[derive(Clone)]
pub struct ToastAction {
    label: ToastContent,
    on_click: ToastClick,
}

impl ToastAction {
    pub fn new(label: impl Into<ToastContent>, on_click: impl Fn(&MouseEvent) + 'static) -> Self {
        Self {
            label: label.into(),
            on_click: Rc::new(on_click),
        }
    }
}

/// A toast's own icon: its kind's icon from the `Toaster`, none, or this
/// one.
#[derive(Clone, Default)]
pub enum ToastIcon {
    #[default]
    Kind,
    Hidden,
    View(ToastView),
}

/// A toast's settings, each one left to its `Toaster` until given: `id`
/// updates the toast shown with that id instead of adding one.
#[derive(Clone, Default)]
pub struct ToastOptions {
    id: Option<ToastId>,
    toaster_id: Option<String>,
    description: Option<ToastContent>,
    icon: Option<ToastIcon>,
    action: Option<ToastAction>,
    cancel: Option<ToastAction>,
    duration: Option<f64>,
    dismissible: Option<bool>,
    position: Option<ToastPosition>,
    close_button: Option<bool>,
    rich_colors: Option<bool>,
    invert: Option<bool>,
    unstyled: Option<bool>,
    class: Option<String>,
    description_class: Option<String>,
    class_names: Option<ToastClassNames>,
    style: Option<String>,
    cancel_button_style: Option<String>,
    action_button_style: Option<String>,
    test_id: Option<String>,
    on_dismiss: Option<ToastCallback>,
    on_auto_close: Option<ToastCallback>,
}

impl ToastOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ToastId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The `Toaster` with this `id` shows the toast, instead of the one
    /// without an id.
    pub fn toaster_id(mut self, toaster_id: impl Into<String>) -> Self {
        self.toaster_id = Some(toaster_id.into());
        self
    }

    pub fn description(mut self, description: impl Into<ToastContent>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: ToastIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn action(mut self, action: ToastAction) -> Self {
        self.action = Some(action);
        self
    }

    pub fn cancel(mut self, cancel: ToastAction) -> Self {
        self.cancel = Some(cancel);
        self
    }

    /// How long the toast stays, in milliseconds; `f64::INFINITY` keeps it.
    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Whether a swipe, the close button or a cancel can dismiss it.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = Some(dismissible);
        self
    }

    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = Some(position);
        self
    }

    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = Some(close_button);
        self
    }

    pub fn rich_colors(mut self, rich_colors: bool) -> Self {
        self.rich_colors = Some(rich_colors);
        self
    }

    pub fn invert(mut self, invert: bool) -> Self {
        self.invert = Some(invert);
        self
    }

    pub fn unstyled(mut self, unstyled: bool) -> Self {
        self.unstyled = Some(unstyled);
        self
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    pub fn description_class(mut self, class: impl Into<String>) -> Self {
        self.description_class = Some(class.into());
        self
    }

    pub fn class_names(mut self, class_names: ToastClassNames) -> Self {
        self.class_names = Some(class_names);
        self
    }

    /// The toast's inline style, written over its place in the stack.
    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }

    pub fn cancel_button_style(mut self, style: impl Into<String>) -> Self {
        self.cancel_button_style = Some(style.into());
        self
    }

    pub fn action_button_style(mut self, style: impl Into<String>) -> Self {
        self.action_button_style = Some(style.into());
        self
    }

    pub fn test_id(mut self, test_id: impl Into<String>) -> Self {
        self.test_id = Some(test_id.into());
        self
    }

    /// Runs when the toast is dismissed: swiped, closed or `dismiss`ed.
    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&ToastId) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(on_dismiss));
        self
    }

    /// Runs when the toast closes on its own, its time up.
    pub fn on_auto_close(mut self, on_auto_close: impl Fn(&ToastId) + 'static) -> Self {
        self.on_auto_close = Some(Rc::new(on_auto_close));
        self
    }

    /// These settings over `self`, as a toast updated by id merges them.
    fn merged(self, newer: Self) -> Self {
        Self {
            id: newer.id.or(self.id),
            toaster_id: newer.toaster_id.or(self.toaster_id),
            description: newer.description.or(self.description),
            icon: newer.icon.or(self.icon),
            action: newer.action.or(self.action),
            cancel: newer.cancel.or(self.cancel),
            duration: newer.duration.or(self.duration),
            dismissible: newer.dismissible.or(self.dismissible),
            position: newer.position.or(self.position),
            close_button: newer.close_button.or(self.close_button),
            rich_colors: newer.rich_colors.or(self.rich_colors),
            invert: newer.invert.or(self.invert),
            unstyled: newer.unstyled.or(self.unstyled),
            class: newer.class.or(self.class),
            description_class: newer.description_class.or(self.description_class),
            class_names: newer.class_names.or(self.class_names),
            style: newer.style.or(self.style),
            cancel_button_style: newer.cancel_button_style.or(self.cancel_button_style),
            action_button_style: newer.action_button_style.or(self.action_button_style),
            test_id: newer.test_id.or(self.test_id),
            on_dismiss: newer.on_dismiss.or(self.on_dismiss),
            on_auto_close: newer.on_auto_close.or(self.on_auto_close),
        }
    }
}

/// What a settled promise's toast shows: its title, and settings such as
/// a description.
#[derive(Clone, Default)]
pub struct ToastResult {
    title: Option<ToastContent>,
    options: ToastOptions,
}

impl ToastResult {
    pub fn new(title: impl Into<ToastContent>) -> Self {
        Self {
            title: Some(title.into()),
            options: ToastOptions::default(),
        }
    }

    pub fn description(mut self, description: impl Into<ToastContent>) -> Self {
        self.options.description = Some(description.into());
        self
    }

    /// Other settings for the settled toast.
    pub fn options(mut self, options: ToastOptions) -> Self {
        self.options = options;
        self
    }
}

impl From<&str> for ToastResult {
    fn from(title: &str) -> Self {
        Self::new(title)
    }
}

impl From<String> for ToastResult {
    fn from(title: String) -> Self {
        Self::new(title)
    }
}

impl From<ToastContent> for ToastResult {
    fn from(title: ToastContent) -> Self {
        Self::new(title)
    }
}

/// The toasts of a promise: one while it runs, then one for its success or
/// its failure. Without `loading`, only the outcome shows; without the
/// outcome's toast, the loading one goes away.
#[derive(Default)]
pub struct PromiseToasts {
    loading: Option<ToastContent>,
    success: Option<ToastResult>,
    error: Option<ToastResult>,
    description: Option<ToastContent>,
    finally: Option<Box<dyn FnOnce()>>,
    options: ToastOptions,
}

impl PromiseToasts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn loading(mut self, loading: impl Into<ToastContent>) -> Self {
        self.loading = Some(loading.into());
        self
    }

    pub fn success(mut self, success: impl Into<ToastResult>) -> Self {
        self.success = Some(success.into());
        self
    }

    pub fn error(mut self, error: impl Into<ToastResult>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// A description for the loading toast and the outcome's.
    pub fn description(mut self, description: impl Into<ToastContent>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Runs once the promise has settled and its toast shows.
    pub fn finally(mut self, finally: impl FnOnce() + 'static) -> Self {
        self.finally = Some(Box::new(finally));
        self
    }

    /// The loading toast's other settings.
    pub fn options(mut self, options: ToastOptions) -> Self {
        self.options = options;
        self
    }
}
