//! The headless avatar: Base UI's `Avatar`, for Dioxus. A root, the image
//! it draws once the picture has loaded, and the fallback it shows until
//! then.
//!
//! ```ignore
//! use ndekoui_dioxus::avatar::{AvatarFallback, AvatarImage, AvatarRoot};
//!
//! rsx! {
//!     AvatarRoot {
//!         AvatarImage { src: "/lena.jpg", alt: "Lena Fischer" }
//!         AvatarFallback { delay: 600, "LF" }
//!     }
//! }
//! ```
//!
//! A script loads the picture, and the page's timer keeps the delay, since
//! Dioxus desktop and mobile run Rust outside the webview.

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::avatar::{is_fallback_shown, loading_status_of, starts_past_delay};
use serde::Serialize;

use crate::motion::use_transition_status;
use crate::time::wait_ms;

pub use ndekoui_core::avatar::ImageLoadingStatus;

/// Loads the picture it receives off the page, as Base UI does with
/// `new Image()`: sends `loading` while the browser fetches it, then
/// `loaded` or `error`, or one of them at once for a picture the browser
/// already has. `src` comes last, as the browser starts fetching as soon as
/// it has it.
const LOAD_IMAGE: &str = r#"
const source = await dioxus.recv();
const image = new Image();
const status = await new Promise((resolve) => {
  image.onload = () => resolve("loaded");
  image.onerror = () => resolve("error");
  if (source.referrerPolicy) {
    image.referrerPolicy = source.referrerPolicy;
  }
  image.crossOrigin = source.crossOrigin ?? null;
  if (source.sizes) {
    image.sizes = source.sizes;
  }
  if (source.srcSet) {
    image.srcset = source.srcSet;
  }
  if (source.src) {
    image.src = source.src;
  }
  if (image.complete) {
    const hasWidth = image.naturalWidth > 0;
    if (hasWidth) {
      resolve("loaded");
      return;
    }
    resolve("error");
    return;
  }
  dioxus.send("loading");
});
image.onload = null;
image.onerror = null;
dioxus.send(status);
"#;

/// What the parts of one avatar share: the status of its image.
#[derive(Clone, Copy)]
struct AvatarContext {
    status: Signal<ImageLoadingStatus>,
}

/// What the browser needs to load a picture, as Base UI hands it to
/// `new Image()`.
#[derive(Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImageSource {
    src: Option<String>,
    src_set: Option<String>,
    sizes: Option<String>,
    cross_origin: Option<String>,
    referrer_policy: Option<String>,
}

/// The load of an image's picture, and where its status goes.
#[derive(Clone, Copy)]
struct ImageLoad {
    status: Signal<ImageLoadingStatus>,
    root: Signal<ImageLoadingStatus>,
    on_change: Option<EventHandler<ImageLoadingStatus>>,
    running: CopyValue<Option<Task>>,
}

impl ImageLoad {
    /// Loads the picture of `source`, in place of the one loading: an
    /// error at once without a source.
    fn start(self, source: ImageSource) {
        self.stop();
        let src = source.src.as_deref();
        let src_set = source.src_set.as_deref();
        let first = loading_status_of(src, src_set);
        let is_loading = first == ImageLoadingStatus::Loading;
        if !is_loading {
            self.set(first);
            return;
        }
        let task = spawn(self.load(source));
        let mut running = self.running;
        running.set(Some(task));
    }

    fn stop(self) {
        let mut running = self.running;
        let started = *running.peek();
        running.set(None);
        if let Some(task) = started {
            task.cancel();
        }
    }

    /// Follows the script's statuses until the picture has loaded or
    /// failed. A renderer without scripts leaves the status as it is.
    async fn load(self, source: ImageSource) {
        let mut script = document::eval(LOAD_IMAGE);
        let sent = script.send(source);
        if sent.is_err() {
            return;
        }
        loop {
            let received = script.recv::<String>().await;
            let Ok(name) = received else {
                return;
            };
            let status = status_named(&name);
            self.set(status);
            let has_ended = status != ImageLoadingStatus::Loading;
            if has_ended {
                return;
            }
        }
    }

    /// Moves the image to `next`, and tells the caller and the root of a
    /// new status, from `Loading` on, as Base UI's image reports it.
    fn set(self, next: ImageLoadingStatus) {
        let mut status = self.status;
        let current = *status.peek();
        let has_changed = next != current;
        if !has_changed {
            return;
        }
        status.set(next);
        let is_reported = next.is_reported();
        if !is_reported {
            return;
        }
        if let Some(handler) = self.on_change {
            handler.call(next);
        }
        let mut root = self.root;
        root.set(next);
    }
}

/// Base UI's `Avatar.Root`: a `<span>` that holds the image and the
/// fallback. Other attributes reach it through `attributes`.
#[component]
pub fn AvatarRoot(
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The image and the fallback.
    children: Element,
) -> Element {
    let status = use_signal(|| ImageLoadingStatus::Idle);
    use_context_provider(|| AvatarContext { status });

    rsx! {
        span { class, ..attributes, {children} }
    }
}

/// Base UI's `Avatar.Image`: an `<img>` drawn once its picture has loaded,
/// which enters with `data-starting-style` and leaves with
/// `data-ending-style`. The picture loads off the page first, with the
/// same source, so the image never shows half drawn. Other attributes, such
/// as `loading`, reach the `<img>` through `attributes`.
#[component]
pub fn AvatarImage(
    /// The address of the picture.
    #[props(into)]
    src: Option<String>,
    /// The text that stands for the picture. It is a prop of its own, since
    /// Dioxus also names a CSS property `alt`.
    #[props(into)]
    alt: Option<String>,
    /// The picture at several widths or densities, as `srcset` lists them.
    #[props(into)]
    src_set: Option<String>,
    /// The width the picture takes for each viewport, as `sizes` gives it.
    #[props(into)]
    sizes: Option<String>,
    /// The CORS mode of the picture's request, as `crossorigin` gives it.
    #[props(into)]
    cross_origin: Option<String>,
    /// What the picture's request tells of the page, as `referrerpolicy`
    /// gives it.
    #[props(into)]
    referrer_policy: Option<String>,
    /// Runs with each new status of the loading, from `Loading` on.
    on_loading_status_change: Option<EventHandler<ImageLoadingStatus>>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = img)] attributes: Vec<Attribute>,
) -> Element {
    let root = use_context::<AvatarContext>();
    let status = use_signal(|| ImageLoadingStatus::Idle);
    let running = use_hook(|| CopyValue::new(None));
    let image_load = ImageLoad {
        status,
        root: root.status,
        on_change: on_loading_status_change,
        running,
    };
    let source = ImageSource {
        src: src.clone(),
        src_set: src_set.clone(),
        sizes: sizes.clone(),
        cross_origin: cross_origin.clone(),
        referrer_policy: referrer_policy.clone(),
    };

    // Effects run once the page has the render, and never on the server.
    let load = use_reactive((&source,), move |(source,)| {
        image_load.start(source);
    });
    use_effect(load);
    use_drop(move || {
        let mut root_status = root.status;
        let Ok(mut status) = root_status.try_write() else {
            return;
        };
        *status = ImageLoadingStatus::Idle;
    });

    let current = *status.read();
    let is_loaded = current.is_loaded();
    let transition = use_transition_status(is_loaded);

    rsx! {
        if transition.is_mounted() {
            img {
                class,
                "data-starting-style": transition.starting_style(),
                "data-ending-style": transition.ending_style(),
                "data-ndekoui-transition": transition.mark(),
                onmounted: move |_| transition.on_mounted(),
                alt,
                crossorigin: cross_origin,
                referrerpolicy: referrer_policy,
                sizes,
                srcset: src_set,
                src,
                ..attributes,
            }
        }
    }
}

/// Base UI's `Avatar.Fallback`: a `<span>` shown while the image has not
/// loaded, once its delay has passed. Other attributes reach it through
/// `attributes`.
#[component]
pub fn AvatarFallback(
    /// How long the fallback waits before it shows, in milliseconds, so a
    /// picture that loads quickly never flashes it.
    #[props(default)]
    delay: u32,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// What stands in for the picture, such as initials or an icon.
    children: Element,
) -> Element {
    let root = use_context::<AvatarContext>();
    let has_delay_passed = use_signal(|| starts_past_delay(delay));
    let timer = use_hook(|| CopyValue::new(None));

    // Effects run once the page has the render, and never on the server.
    let wait = use_reactive((&delay,), move |(delay,)| {
        wait_out(delay, has_delay_passed, timer);
    });
    use_effect(wait);

    let status = *root.status.read();
    let has_passed = *has_delay_passed.read();
    let is_shown = is_fallback_shown(status, delay, has_passed);

    rsx! {
        if is_shown {
            span { class, ..attributes, {children} }
        }
    }
}

/// The status the script names.
fn status_named(name: &str) -> ImageLoadingStatus {
    match name {
        "loading" => ImageLoadingStatus::Loading,
        "loaded" => ImageLoadingStatus::Loaded,
        _ => ImageLoadingStatus::Error,
    }
}

/// Waits out a delay, in place of the one running, then marks it passed.
/// No delay passes at once, and stays passed even if a delay comes later,
/// as with Base UI.
fn wait_out(delay: u32, mut has_delay_passed: Signal<bool>, mut timer: CopyValue<Option<Task>>) {
    let started = *timer.peek();
    timer.set(None);
    if let Some(task) = started {
        task.cancel();
    }
    let has_delay = delay > 0;
    if !has_delay {
        has_delay_passed.set(true);
        return;
    }
    let milliseconds = u64::from(delay);
    let task = spawn(async move {
        wait_ms(milliseconds).await;
        has_delay_passed.set(true);
    });
    timer.set(Some(task));
}
