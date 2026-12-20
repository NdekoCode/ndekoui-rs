#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageLoadingStatus {
    #[default]
    Idle,
    Loading,
    Loaded,
    Error,
}

impl ImageLoadingStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Loading => "loading",
            Self::Loaded => "loaded",
            Self::Error => "error",
        }
    }

    pub fn is_loaded(self) -> bool {
        self == Self::Loaded
    }

    pub fn is_reported(self) -> bool {
        self != Self::Idle
    }
}

pub fn loading_status_of(src: Option<&str>, src_set: Option<&str>) -> ImageLoadingStatus {
    let has_src = is_given(src);
    let has_src_set = is_given(src_set);
    let has_source = has_src || has_src_set;
    if has_source {
        return ImageLoadingStatus::Loading;
    }
    ImageLoadingStatus::Error
}

pub fn finished_status_of(natural_width: u32) -> ImageLoadingStatus {
    let has_width = natural_width > 0;
    if has_width {
        return ImageLoadingStatus::Loaded;
    }
    ImageLoadingStatus::Error
}

fn is_given(source: Option<&str>) -> bool {
    source.is_some_and(|text| !text.is_empty())
}

pub fn starts_past_delay(delay_ms: u32) -> bool {
    delay_ms == 0
}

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
