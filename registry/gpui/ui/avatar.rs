#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::path::{Path, PathBuf};

use gpui::{ImageSource, ImgResourceLoader, Role};
pub use ndekoui_gpui::avatar::ImageLoadingStatus;
use ndekoui_gpui::avatar::{is_fallback_shown, starts_past_delay};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{entering, nothing};
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::motion::use_transition_status;
use ndekoui_gpui::prelude::*;

use crate::components::lib::mesh::mesh_of;

const FADE_MS: u64 = 200;

fn avatar() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_full()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .select_none()
        .ring(theme.hairline, theme.foreground.opacity(0.1))
}

fn avatar_image() -> Look {
    Look::new()
        .size_full()
        .rounded_inherit()
        .transition(Moves::OPACITY, FADE_MS, Curve::Default)
}

fn avatar_fallback() -> Look {
    Look::new()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .rounded_inherit()
        .bg(theme().muted)
}

fn fill_of(seed: Option<&SharedString>) -> Look {
    let Some(seed) = seed else {
        return Look::new().bg(theme().muted);
    };
    mesh_of(seed).look()
}

#[derive(Clone, Copy)]
struct AvatarScope {
    status: Signal<ImageLoadingStatus>,
}

control! {
    Avatar as "avatar" {
        texts { seed }
    }
}

impl RenderOnce for Avatar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = AvatarScope {
            status: use_signal(window, cx, ImageLoadingStatus::default),
        };
        let look = cn([avatar(), fill_of(self.seed.as_ref()), self.look]);
        let root = self.attributes.draw(look).children(self.children);
        provide(scope, root)
    }
}

/// A picture that the user picked is a path on the machine. The others are addresses or assets of
/// the app.
fn source_of(src: &str) -> ImageSource {
    let path = Path::new(src);
    let is_picked = path.is_absolute() && path.is_file();
    if is_picked {
        return PathBuf::from(src).into();
    }
    src.into()
}

fn status_of(source: &ImageSource, window: &mut Window, cx: &mut App) -> ImageLoadingStatus {
    let ImageSource::Resource(resource) = source else {
        return ImageLoadingStatus::Loaded;
    };
    match window.use_asset::<ImgResourceLoader>(resource, cx) {
        None => ImageLoadingStatus::Loading,
        Some(Ok(_)) => ImageLoadingStatus::Loaded,
        Some(Err(_)) => ImageLoadingStatus::Error,
    }
}

control! {
    AvatarImage as "avatar-image" {
        texts { src, alt }
        events { on_loading_status_change(ImageLoadingStatus) }
    }
}

impl RenderOnce for AvatarImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let avatar = use_context::<AvatarScope>(window, cx);
        let src = self.src.filter(|src| !src.is_empty());
        let source = src.as_deref().map(source_of);
        let mut status = ImageLoadingStatus::Error;
        if let Some(source) = &source {
            status = status_of(source, window, cx);
        }
        let on_change = self.on_loading_status_change;
        use_reactive_effect(window, cx, status, move |status| {
            if let Some(on_change) = &on_change {
                on_change.call(status);
            }
            avatar.status.set(status);
        });
        use_drop(window, cx, move || {
            avatar.status.set(ImageLoadingStatus::Idle);
        });
        let is_loaded = status.is_loaded();
        let presence = use_transition_status(window, cx, is_loaded, FADE_MS as f64);
        let shown = source.filter(|_| presence.is_mounted());
        let Some(source) = shown else {
            return nothing();
        };
        let look = entering(presence, avatar_image(), |look| look.opacity(0.0));
        let mut attributes = self.attributes;
        let alt = self.alt.filter(|alt| !alt.is_empty());
        if alt.is_some() {
            attributes.set_default_role(Role::Image);
        }
        attributes.set_default_label(alt);
        let picture = img(source)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .look(Look::new().size_full().rounded_inherit());
        attributes
            .draw(cn([look, self.look]))
            .child(picture)
            .into_any_element()
    }
}

control! {
    AvatarFallback as "avatar-fallback" {
        props { delay: u32 = 0 }
    }
}

impl RenderOnce for AvatarFallback {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let avatar = use_context::<AvatarScope>(window, cx);
        let delay = self.delay;
        let has_delay_passed = use_signal(window, cx, || starts_past_delay(delay));
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let stop = move || {
            let started = timer.with_mut(Option::take);
            if let Some(started) = started {
                started.clear();
            }
        };
        use_reactive_effect(window, cx, delay, move |delay| {
            stop();
            if starts_past_delay(delay) {
                has_delay_passed.set(true);
                return;
            }
            let pass = move || has_delay_passed.set(true);
            timer.set(Some(start_timeout(pass, delay.into())));
        });
        use_drop(window, cx, stop);
        let is_shown = is_fallback_shown(avatar.status.get(), delay, has_delay_passed.get());
        if !is_shown {
            return nothing();
        }
        self.attributes
            .draw(cn([avatar_fallback(), self.look]))
            .children(self.children)
            .into_any_element()
    }
}
