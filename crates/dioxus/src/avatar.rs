use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::avatar::{is_fallback_shown, loading_status_of, starts_past_delay};
use serde::Serialize;

use crate::motion::use_transition_status;
use crate::time::wait_ms;

pub use ndekoui_core::avatar::ImageLoadingStatus;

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

#[derive(Clone, Copy)]
struct AvatarContext {
    status: Signal<ImageLoadingStatus>,
}

#[derive(Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImageSource {
    src: Option<String>,
    src_set: Option<String>,
    sizes: Option<String>,
    cross_origin: Option<String>,
    referrer_policy: Option<String>,
}

#[derive(Clone, Copy)]
struct ImageLoad {
    status: Signal<ImageLoadingStatus>,
    root: Signal<ImageLoadingStatus>,
    on_change: Option<EventHandler<ImageLoadingStatus>>,
    running: CopyValue<Option<Task>>,
}

impl ImageLoad {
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

#[component]
pub fn AvatarRoot(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let status = use_signal(|| ImageLoadingStatus::Idle);
    use_context_provider(|| AvatarContext { status });

    rsx! {
        span { class, ..attributes, {children} }
    }
}

#[component]
pub fn AvatarImage(
    #[props(into)] src: Option<String>,
    #[props(into)] alt: Option<String>,
    #[props(into)] src_set: Option<String>,
    #[props(into)] sizes: Option<String>,
    #[props(into)] cross_origin: Option<String>,
    #[props(into)] referrer_policy: Option<String>,
    on_loading_status_change: Option<EventHandler<ImageLoadingStatus>>,
    #[props(into)] class: Option<String>,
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

#[component]
pub fn AvatarFallback(
    #[props(default)] delay: u32,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root = use_context::<AvatarContext>();
    let has_delay_passed = use_signal(|| starts_past_delay(delay));
    let timer = use_hook(|| CopyValue::new(None));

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

fn status_named(name: &str) -> ImageLoadingStatus {
    match name {
        "loading" => ImageLoadingStatus::Loading,
        "loaded" => ImageLoadingStatus::Loaded,
        _ => ImageLoadingStatus::Error,
    }
}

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
