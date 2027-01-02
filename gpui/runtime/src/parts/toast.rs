//! The toasts of the application. Anything can add one, `ui/sonner` draws them.

use std::rc::Rc;

use gpui::{AnyElement, ClickEvent};
pub use ndekoui_core::toast::{
    Swipe, SwipeAmount, SwipeDirections, SwipeEnd, SwipeOut, ToastId, ToastPosition, ToastTimer,
    ToastType, closes_on_its_own, toast_duration,
};

use crate::look::Look;
use crate::state::{Signal, owner, spawn};

pub type ToastView = Rc<dyn Fn() -> AnyElement>;

#[derive(Clone)]
pub enum ToastContent {
    Text(String),
    View(ToastView),
}

impl ToastContent {
    pub fn view(view: impl Fn() -> AnyElement + 'static) -> Self {
        Self::View(Rc::new(view))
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

pub type ToastClick = Rc<dyn Fn(&ClickEvent)>;

pub type ToastCallback = Rc<dyn Fn(&ToastId)>;

#[derive(Clone)]
pub struct ToastAction {
    pub label: ToastContent,
    pub on_click: ToastClick,
}

impl ToastAction {
    pub fn new(label: impl Into<ToastContent>, on_click: impl Fn(&ClickEvent) + 'static) -> Self {
        Self {
            label: label.into(),
            on_click: Rc::new(on_click),
        }
    }
}

#[derive(Clone, Default)]
pub enum ToastIcon {
    /// The icon of the kind of toast.
    #[default]
    Kind,
    Hidden,
    View(ToastView),
}

#[derive(Clone, Default)]
pub struct ToastOptions {
    pub id: Option<ToastId>,
    pub description: Option<ToastContent>,
    pub icon: Option<ToastIcon>,
    pub action: Option<ToastAction>,
    pub cancel: Option<ToastAction>,
    pub duration: Option<f64>,
    pub dismissible: Option<bool>,
    pub position: Option<ToastPosition>,
    pub close_button: Option<bool>,
    pub look: Option<Look>,
    pub on_dismiss: Option<ToastCallback>,
    pub on_auto_close: Option<ToastCallback>,
}

impl ToastOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn id(mut self, id: impl Into<ToastId>) -> Self {
        self.id = Some(id.into());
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

    /// In milliseconds. `f64::INFINITY` keeps the toast until someone dismisses it.
    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = Some(duration);
        self
    }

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

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&ToastId) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(on_dismiss));
        self
    }

    pub fn on_auto_close(mut self, on_auto_close: impl Fn(&ToastId) + 'static) -> Self {
        self.on_auto_close = Some(Rc::new(on_auto_close));
        self
    }

    fn merged(self, newer: Self) -> Self {
        Self {
            id: newer.id.or(self.id),
            description: newer.description.or(self.description),
            icon: newer.icon.or(self.icon),
            action: newer.action.or(self.action),
            cancel: newer.cancel.or(self.cancel),
            duration: newer.duration.or(self.duration),
            dismissible: newer.dismissible.or(self.dismissible),
            position: newer.position.or(self.position),
            close_button: newer.close_button.or(self.close_button),
            look: newer.look.or(self.look),
            on_dismiss: newer.on_dismiss.or(self.on_dismiss),
            on_auto_close: newer.on_auto_close.or(self.on_auto_close),
        }
    }
}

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

    pub fn description(mut self, description: impl Into<ToastContent>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn finally(mut self, finally: impl FnOnce() + 'static) -> Self {
        self.finally = Some(Box::new(finally));
        self
    }

    pub fn options(mut self, options: ToastOptions) -> Self {
        self.options = options;
        self
    }
}

#[derive(Clone)]
pub struct ToastRecord {
    pub id: ToastId,
    pub title: Option<ToastContent>,
    pub kind: ToastType,
    /// Draws the whole toast in place of the usual one.
    pub custom: Option<ToastView>,
    pub options: ToastOptions,
    /// Changes when the toast is written again.
    pub revision: u64,
    pub is_leaving: bool,
}

#[derive(Default)]
struct Store {
    /// The last one written first.
    records: Vec<ToastRecord>,
    last_number: u64,
}

thread_local! {
    static STORE: Signal<Store> = Signal::new_detached(Store::default());
}

fn store() -> Signal<Store> {
    STORE.with(|store| *store)
}

struct Written {
    title: Option<ToastContent>,
    kind: ToastType,
    custom: Option<ToastView>,
    options: ToastOptions,
}

fn next_number() -> u64 {
    store().with_mut(|store| {
        store.last_number += 1;
        store.last_number
    })
}

fn write(written: Written) -> ToastId {
    let revision = next_number();
    let given_id = written.options.id.clone();
    let id = given_id.unwrap_or(ToastId::Number(revision));
    let mut record = ToastRecord {
        id: id.clone(),
        title: written.title,
        kind: written.kind,
        custom: written.custom,
        options: written.options,
        revision,
        is_leaving: false,
    };
    store().with_mut(|store| {
        let place = store.records.iter().position(|known| known.id == id);
        let Some(place) = place else {
            store.records.insert(0, record);
            return;
        };
        let known = store.records[place].clone();
        if !known.is_leaving {
            record.options = known.options.merged(record.options);
            record.custom = record.custom.or(known.custom);
        }
        store.records[place] = record;
    });
    id
}

fn write_kind(kind: ToastType, title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    write(Written {
        title: Some(title.into()),
        kind,
        custom: None,
        options,
    })
}

pub fn message(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    write_kind(ToastType::Default, title, options)
}

pub fn success(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    write_kind(ToastType::Success, title, options)
}

pub fn info(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    write_kind(ToastType::Info, title, options)
}

pub fn warning(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    write_kind(ToastType::Warning, title, options)
}

pub fn error(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    write_kind(ToastType::Error, title, options)
}

pub fn loading(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    write_kind(ToastType::Loading, title, options)
}

pub fn custom(render: impl Fn(ToastId) -> AnyElement + 'static, options: ToastOptions) -> ToastId {
    let given_id = options.id.clone();
    let id = given_id.unwrap_or_else(|| ToastId::Number(next_number()));
    let view_id = id.clone();
    let view: ToastView = Rc::new(move || render(view_id.clone()));
    write(Written {
        title: None,
        kind: ToastType::Default,
        custom: Some(view),
        options: options.id(id),
    })
}

pub fn dismiss(id: impl Into<ToastId>) -> ToastId {
    let id = id.into();
    store().with_mut(|store| {
        let record = store.records.iter_mut().find(|record| record.id == id);
        if let Some(record) = record {
            record.is_leaving = true;
        }
    });
    id
}

pub fn dismiss_all() {
    store().with_mut(|store| {
        for record in &mut store.records {
            record.is_leaving = true;
        }
    });
}

/// Shows a toast that waits for the work, then what came out of it.
pub fn promise<T, E>(
    future: impl Future<Output = Result<T, E>> + 'static,
    toasts: PromiseToasts,
) -> Option<ToastId>
where
    T: 'static,
    E: 'static,
{
    let PromiseToasts {
        loading,
        success,
        error,
        description,
        finally,
        options,
    } = toasts;
    let mut loading_id = None;
    if let Some(title) = loading {
        let mut loading_options = options;
        loading_options.description = description.clone();
        let id = write(Written {
            title: Some(title),
            kind: ToastType::Loading,
            custom: None,
            options: loading_options,
        });
        loading_id = Some(id);
    }
    let settled_id = loading_id.clone();
    let work = async move {
        let outcome = future.await;
        let (kind, result) = match outcome {
            Ok(_) => (ToastType::Success, success),
            Err(_) => (ToastType::Error, error),
        };
        match result {
            Some(result) => show_outcome(settled_id, kind, result, description),
            None => {
                if let Some(id) = settled_id {
                    dismiss(id);
                }
            }
        }
        if let Some(finally) = finally {
            finally();
        }
    };
    // The work outlives the component that started it.
    owner::enter(None, || spawn(work));
    loading_id
}

fn show_outcome(
    id: Option<ToastId>,
    kind: ToastType,
    result: ToastResult,
    description: Option<ToastContent>,
) {
    let settled = ToastOptions {
        id,
        description,
        ..ToastOptions::default()
    };
    write(Written {
        title: result.title,
        kind,
        custom: None,
        options: settled.merged(result.options),
    });
}

/// The toasts to draw, the last one written first. Whoever reads them is drawn again when they
/// change.
pub fn shown() -> Vec<ToastRecord> {
    store().read().records.clone()
}

/// Called once a toast has left the window. One written again meanwhile stays.
pub fn forget(id: &ToastId) {
    store().with_mut(|store| {
        store
            .records
            .retain(|record| record.id != *id || !record.is_leaving);
    });
}
