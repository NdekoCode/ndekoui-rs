//! The rules of Base UI 1.9.0's `Avatar`: the steps its image goes through
//! while it loads, and when its fallback shows.
//!
//! ```
//! use ndekoui_core::avatar::{ImageLoadingStatus, is_fallback_shown, loading_status_of};
//!
//! let status = loading_status_of(Some("/lena.jpg"), None);
//! assert_eq!(status, ImageLoadingStatus::Loading);
//! assert!(is_fallback_shown(status, 0, false));
//! assert!(!is_fallback_shown(ImageLoadingStatus::Loaded, 0, true));
//! ```

/// Where an avatar's image stands in its loading, as Base UI names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageLoadingStatus {
    /// Nothing asked yet: the first render, on the server and in the
    /// browser.
    #[default]
    Idle,
    /// The browser fetches the image.
    Loading,
    /// The image can be drawn.
    Loaded,
    /// No source, or the image failed to load.
    Error,
}

impl ImageLoadingStatus {
    /// The status as Base UI hands it to `onLoadingStatusChange`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Loading => "loading",
            Self::Loaded => "loaded",
            Self::Error => "error",
        }
    }

    /// Whether the image can be drawn: Base UI draws the `<img>` only then.
    pub fn is_loaded(self) -> bool {
        self == Self::Loaded
    }

    /// Whether the root hears of the status: every status but `Idle`, as
    /// Base UI's image reports it.
    pub fn is_reported(self) -> bool {
        self != Self::Idle
    }
}

/// The status an image starts loading in, from its `src` and its `srcSet`:
/// an error at once when it has neither, as Base UI's
/// `useImageLoadingStatus` gives it, and loading otherwise. An empty one
/// counts as none, as JavaScript's `!src` does.
pub fn loading_status_of(src: Option<&str>, src_set: Option<&str>) -> ImageLoadingStatus {
    let has_src = is_given(src);
    let has_src_set = is_given(src_set);
    let has_source = has_src || has_src_set;
    if has_source {
        return ImageLoadingStatus::Loading;
    }
    ImageLoadingStatus::Error
}

/// The status of an image the browser has finished with, from its natural
/// width: an image without width failed.
pub fn finished_status_of(natural_width: u32) -> ImageLoadingStatus {
    let has_width = natural_width > 0;
    if has_width {
        return ImageLoadingStatus::Loaded;
    }
    ImageLoadingStatus::Error
}

/// Whether a source is given and not empty.
fn is_given(source: Option<&str>) -> bool {
    source.is_some_and(|text| !text.is_empty())
}

/// Whether the fallback has waited out its delay on its first render: only
/// a delay of 0 has, so the server draws it.
pub fn starts_past_delay(delay_ms: u32) -> bool {
    delay_ms == 0
}

/// Whether the fallback shows: while the image is not loaded, once its
/// delay, in milliseconds, has passed.
pub fn is_fallback_shown(
    status: ImageLoadingStatus,
    delay_ms: u32,
    has_delay_passed: bool,
) -> bool {
    let is_waiting_for_image = !status.is_loaded();
    let has_no_delay = delay_ms == 0;
    let may_show = has_no_delay || has_delay_passed;
    is_waiting_for_image && may_show
}
