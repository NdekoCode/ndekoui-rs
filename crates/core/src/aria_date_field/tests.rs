//! The cases come from React's page (`/view/kit/datefield-rac`), read in
//! Chromium with the clock on 2026-11-20.

use super::*;

#[test]
fn segment_keys_need_their_exact_modifiers() {
    let none = KeyModifiers::default();
    let shift = KeyModifiers {
        shift: true,
        ..KeyModifiers::default()
    };
    let meta = KeyModifiers {
        meta: true,
        ..KeyModifiers::default()
    };
    assert_eq!(
        segment_key("ArrowUp", none, true),
        Some(SegmentKey::Increment)
    );
    assert_eq!(segment_key("ArrowUp", shift, true), None);
    assert_eq!(segment_key("Delete", none, false), Some(SegmentKey::Erase));
    assert_eq!(segment_key("a", meta, true), Some(SegmentKey::SelectAll));
    assert_eq!(segment_key("a", meta, false), None);
    assert_eq!(segment_key("1", none, true), None);
    assert_eq!(group_key("ArrowRight", none), Some(GroupKey::Next));
    assert_eq!(group_key("ArrowLeft", shift), None);
}
