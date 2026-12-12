//! What the image upload buttons share: the row that shows the picked
//! file's name, and the readings of the picked image.

use ndekoui_leptos::motion::{CubicBezier, Length, PresenceMotion, Target, Transition};

use crate::components::hooks::use_file_upload::FileWithPreview;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ROW_ENTER_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_EXIT_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ROW_ENTER_TRANSITION,
    delay: 0.0,
    exit_transition: ROW_EXIT_TRANSITION,
    exit_delay: 0.0,
};

const ROW_FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ROW_ENTER_TRANSITION,
    delay: 0.0,
    exit_transition: ROW_EXIT_TRANSITION,
    exit_delay: 0.0,
};

/// How the row with the file's name opens and closes.
pub fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE_VARIANTS;
    }
    ROW_VARIANTS
}

pub fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

pub fn name_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    let name = image.file.name();
    Some(name)
}

pub fn id_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    let id = image.id.clone();
    Some(id)
}

/// The name the row shows: the picked file's, or the last one while the
/// row closes, as motion keeps a leaving element's last content.
pub fn kept_name_of(current: Option<String>, previous: Option<&String>) -> String {
    if let Some(current) = current {
        return current;
    }
    let Some(previous) = previous else {
        return String::new();
    };
    previous.clone()
}
