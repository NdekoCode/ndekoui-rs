//! The page's toasts, as `toast()` keeps them: the history, and the stacks
//! listening to it. Each new or updated toast reaches every stack; a
//! dismissal reaches them on the next frame.

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::rc::Rc;

use dioxus::core::{Task, spawn_forever};
use dioxus::prelude::*;
use ndekoui_core::toast::{Dismissal, HasToastId, ToastHistory, ToastId, ToastType};

use super::{PromiseToasts, ToastContent, ToastOptions, ToastResult, ToastView};

/// Waits for the page's next frame.
const NEXT_FRAME: &str = "await new Promise((resolve) => requestAnimationFrame(resolve));";

/// Waits for the page's next frame, as `requestAnimationFrame` gives it.
pub(super) async fn wait_frame() {
    let frame = document::eval(NEXT_FRAME);
    let _ = frame.await;
}

/// A toast as the stacks receive it.
#[derive(Clone)]
pub(crate) struct ToastRecord {
    pub(crate) id: ToastId,
    pub(crate) title: Option<ToastContent>,
    pub(crate) kind: Option<ToastType>,
    /// A custom toast's view, drawn in place of the title.
    pub(crate) custom: Option<ToastView>,
    pub(crate) is_promise: bool,
    pub(crate) options: ToastOptions,
    /// Counts the record's updates, so a stack sees each one.
    pub(crate) revision: u64,
}

impl PartialEq for ToastRecord {
    fn eq(&self, other: &Self) -> bool {
        let is_same_toast = self.id == other.id;
        is_same_toast && self.revision == other.revision
    }
}

impl HasToastId for ToastRecord {
    fn toast_id(&self) -> &ToastId {
        &self.id
    }
}

/// What the stacks hear.
#[derive(Clone)]
pub(crate) enum Published {
    Toast(Box<ToastRecord>),
    Dismiss(ToastId),
}

type Subscriber = Rc<dyn Fn(Published)>;

#[derive(Default)]
struct Store {
    history: ToastHistory<ToastRecord>,
    subscribers: Vec<(u64, Subscriber)>,
    next_key: u64,
    frames: HashMap<ToastId, Task>,
    revision: u64,
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store::default());
}

/// What a call adds or changes.
struct ToastUpdate {
    title: Option<ToastContent>,
    kind: Option<ToastType>,
    custom: Option<ToastView>,
    is_promise: bool,
    options: ToastOptions,
}

impl ToastUpdate {
    fn new(title: Option<ToastContent>, kind: Option<ToastType>, options: ToastOptions) -> Self {
        Self {
            title,
            kind,
            custom: None,
            is_promise: false,
            options,
        }
    }
}

/// Listens to the toasts, starting with those shown now, oldest first.
pub(crate) fn subscribe(subscriber: impl Fn(Published) + 'static) -> u64 {
    let subscriber: Subscriber = Rc::new(subscriber);
    let (key, shown) = STORE.with_borrow_mut(|store| {
        let key = store.next_key;
        store.next_key += 1;
        store.subscribers.push((key, subscriber.clone()));
        (key, store.history.shown())
    });
    for record in shown {
        subscriber(Published::Toast(Box::new(record)));
    }
    key
}

pub(crate) fn unsubscribe(key: u64) {
    STORE.with_borrow_mut(|store| {
        store.subscribers.retain(|(known, _)| *known != key);
    });
}

fn publish(published: Published) {
    let subscribers = STORE.with_borrow(|store| {
        let mut subscribers = Vec::new();
        for (_, subscriber) in &store.subscribers {
            subscribers.push(subscriber.clone());
        }
        subscribers
    });
    for subscriber in subscribers {
        subscriber(published.clone());
    }
}

fn create(update: ToastUpdate) -> ToastId {
    let given_id = update.options.id.clone();
    let (record, waiting_frame) = STORE.with_borrow_mut(|store| {
        let id = store.history.id_for(given_id);
        store.revision += 1;
        let revision = store.revision;
        let created = store
            .history
            .create(&id, |existing| record_of(existing, update, &id, revision));
        let mut waiting_frame = None;
        if created.cancels_dismissal {
            waiting_frame = store.frames.remove(&id);
        }
        (created.record, waiting_frame)
    });
    if let Some(frame) = waiting_frame {
        frame.cancel();
    }
    let id = record.id.clone();
    publish(Published::Toast(Box::new(record)));
    id
}

/// The toast `update` makes: a new one, or `existing` with the given
/// settings over its own. The title and the kind are always the call's.
fn record_of(
    existing: Option<&ToastRecord>,
    update: ToastUpdate,
    id: &ToastId,
    revision: u64,
) -> ToastRecord {
    let ToastUpdate {
        title,
        kind,
        custom,
        is_promise,
        options,
    } = update;
    let Some(existing) = existing else {
        return ToastRecord {
            id: id.clone(),
            title,
            kind,
            custom,
            is_promise,
            options,
            revision,
        };
    };
    let custom = custom.or_else(|| existing.custom.clone());
    let is_promise = is_promise || existing.is_promise;
    let options = existing.options.clone().merged(options);
    ToastRecord {
        id: id.clone(),
        title,
        kind,
        custom,
        is_promise,
        options,
        revision,
    }
}

/// `toast()`: a toast without a kind, or the toast with the given id turned
/// into one.
pub fn message(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    let update = ToastUpdate::new(Some(title.into()), None, options);
    create(update)
}

pub fn success(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    let update = ToastUpdate::new(Some(title.into()), Some(ToastType::Success), options);
    create(update)
}

pub fn info(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    let update = ToastUpdate::new(Some(title.into()), Some(ToastType::Info), options);
    create(update)
}

pub fn warning(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    let update = ToastUpdate::new(Some(title.into()), Some(ToastType::Warning), options);
    create(update)
}

pub fn error(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    let update = ToastUpdate::new(Some(title.into()), Some(ToastType::Error), options);
    create(update)
}

/// A toast that waits: it shows the `Toaster`'s loading icon and never
/// closes on its own.
pub fn loading(title: impl Into<ToastContent>, options: ToastOptions) -> ToastId {
    let update = ToastUpdate::new(Some(title.into()), Some(ToastType::Loading), options);
    create(update)
}

/// A toast that draws `render`'s view, which receives the toast's id, in
/// place of a title.
pub fn custom(render: impl Fn(ToastId) -> Element + 'static, options: ToastOptions) -> ToastId {
    let given_id = options.id.clone();
    let id = STORE.with_borrow_mut(|store| store.history.id_for(given_id));
    let view_id = id.clone();
    let view: ToastView = Rc::new(move || render(view_id.clone()));
    let options = options.id(id);
    let update = ToastUpdate {
        title: None,
        kind: None,
        custom: Some(view),
        is_promise: false,
        options,
    };
    create(update)
}

/// Dismisses the toast with this id: it leaves on the next frame.
pub fn dismiss(id: impl Into<ToastId>) -> ToastId {
    let id = id.into();
    let dismissal = STORE.with_borrow_mut(|store| store.history.dismiss(Some(id.clone())));
    let Dismissal::Next {
        id,
        replaces_pending,
    } = dismissal
    else {
        return id;
    };
    if replaces_pending {
        let waiting_frame = STORE.with_borrow_mut(|store| store.frames.remove(&id));
        if let Some(frame) = waiting_frame {
            frame.cancel();
        }
    }
    let frame_id = id.clone();
    let frame = spawn_forever(async move {
        wait_frame().await;
        send_dismissal(frame_id);
    });
    STORE.with_borrow_mut(|store| store.frames.insert(id.clone(), frame));
    id
}

fn send_dismissal(id: ToastId) {
    STORE.with_borrow_mut(|store| {
        store.history.dismissal_sent(&id);
        store.frames.remove(&id);
    });
    publish(Published::Dismiss(id));
}

/// Dismisses every toast shown.
pub fn dismiss_all() {
    let dismissal = STORE.with_borrow_mut(|store| store.history.dismiss(None));
    let Dismissal::All(ids) = dismissal else {
        return;
    };
    for id in ids {
        publish(Published::Dismiss(id));
    }
}

/// Follows `future` with toasts: `toasts`' loading toast while it runs,
/// then its success or error toast in its place. It returns the loading
/// toast's id, if it shows one.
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
    if let Some(loading) = loading {
        let mut loading_options = options;
        loading_options.description = description.clone();
        let update = ToastUpdate {
            title: Some(loading),
            kind: Some(ToastType::Loading),
            custom: None,
            is_promise: true,
            options: loading_options,
        };
        loading_id = Some(create(update));
    }
    let settled_id = loading_id.clone();
    spawn_forever(async move {
        let outcome = future.await;
        let is_success = outcome.is_ok();
        let settled = outcome_toast(is_success, success, error);
        let shows_outcome = settled.is_some();
        if let Some((kind, result)) = settled {
            show_outcome(settled_id.clone(), kind, result, description);
        }
        let still_loading = !shows_outcome;
        if still_loading && let Some(id) = settled_id {
            dismiss(id);
        }
        if let Some(finally) = finally {
            finally();
        }
    });
    loading_id
}

fn outcome_toast(
    is_success: bool,
    success: Option<ToastResult>,
    error: Option<ToastResult>,
) -> Option<(ToastType, ToastResult)> {
    if is_success {
        let result = success?;
        return Some((ToastType::Success, result));
    }
    let result = error?;
    Some((ToastType::Error, result))
}

/// The settled toast: the loading toast updated, or a new one. Its
/// description is the promise's, unless the outcome brings its own.
fn show_outcome(
    id: Option<ToastId>,
    kind: ToastType,
    result: ToastResult,
    description: Option<ToastContent>,
) {
    let ToastResult { title, options } = result;
    let mut settled_options = ToastOptions {
        description,
        ..ToastOptions::default()
    };
    settled_options.id = id;
    let options = settled_options.merged(options);
    let update = ToastUpdate::new(title, Some(kind), options);
    create(update);
}
