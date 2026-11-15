//! The loading steps of an avatar's image and the rules of its fallback,
//! as Base UI 1.9.0's `Avatar` follows them.

use ndekoui_core::avatar::{
    ImageLoadingStatus, finished_status_of, is_fallback_shown, loading_status_of, starts_past_delay,
};

const STATUSES: [ImageLoadingStatus; 4] = [
    ImageLoadingStatus::Idle,
    ImageLoadingStatus::Loading,
    ImageLoadingStatus::Loaded,
    ImageLoadingStatus::Error,
];

#[test]
fn a_status_reads_as_base_ui_names_it() {
    let mut names = Vec::new();
    for status in STATUSES {
        names.push(status.as_str());
    }
    assert_eq!(names, ["idle", "loading", "loaded", "error"]);
}

#[test]
fn an_image_starts_idle_and_only_a_loaded_one_is_drawn() {
    assert_eq!(ImageLoadingStatus::default(), ImageLoadingStatus::Idle);
    for status in STATUSES {
        let is_loaded = status == ImageLoadingStatus::Loaded;
        assert_eq!(status.is_loaded(), is_loaded, "{status:?}");
    }
}

#[test]
fn the_root_hears_of_every_status_but_idle() {
    for status in STATUSES {
        let is_idle = status == ImageLoadingStatus::Idle;
        assert_eq!(status.is_reported(), !is_idle, "{status:?}");
    }
}

#[test]
fn an_image_without_a_source_fails_at_once() {
    assert_eq!(loading_status_of(None, None), ImageLoadingStatus::Error);
    assert_eq!(loading_status_of(Some(""), None), ImageLoadingStatus::Error);
    assert_eq!(
        loading_status_of(Some(""), Some("")),
        ImageLoadingStatus::Error
    );
}

#[test]
fn an_image_with_a_source_starts_loading() {
    let from_src = loading_status_of(Some("/lena.jpg"), None);
    assert_eq!(from_src, ImageLoadingStatus::Loading);
    let from_set = loading_status_of(None, Some("/lena.jpg 1x, /lena@2x.jpg 2x"));
    assert_eq!(from_set, ImageLoadingStatus::Loading);
    let from_both = loading_status_of(Some(""), Some("/lena.jpg 1x"));
    assert_eq!(from_both, ImageLoadingStatus::Loading);
}

#[test]
fn a_finished_image_without_width_failed() {
    assert_eq!(finished_status_of(0), ImageLoadingStatus::Error);
    assert_eq!(finished_status_of(1), ImageLoadingStatus::Loaded);
    assert_eq!(finished_status_of(640), ImageLoadingStatus::Loaded);
}

#[test]
fn a_fallback_without_delay_shows_until_the_image_has_loaded() {
    assert!(starts_past_delay(0));
    for status in STATUSES {
        let is_shown = is_fallback_shown(status, 0, false);
        let is_loaded = status == ImageLoadingStatus::Loaded;
        assert_eq!(is_shown, !is_loaded, "{status:?}");
    }
}

#[test]
fn a_fallback_with_a_delay_waits_it_out() {
    assert!(!starts_past_delay(600));
    let waiting = is_fallback_shown(ImageLoadingStatus::Loading, 600, false);
    assert!(!waiting);
    let past = is_fallback_shown(ImageLoadingStatus::Loading, 600, true);
    assert!(past);
    let failed = is_fallback_shown(ImageLoadingStatus::Error, 600, true);
    assert!(failed);
}

#[test]
fn a_loaded_image_hides_the_fallback_whatever_its_delay() {
    let shown = is_fallback_shown(ImageLoadingStatus::Loaded, 600, true);
    assert!(!shown);
}
