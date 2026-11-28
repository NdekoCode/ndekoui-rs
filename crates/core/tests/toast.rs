use ndekoui_core::toast::{ToastClassNames, ToastPosition, ToastType, ToasterTheme, class_key};
#[test]
fn types_name_their_classes() {
    assert_eq!(class_key(None), "default");
    assert_eq!(class_key(Some(ToastType::Success)), "success");
    assert_eq!(ToastType::Loading.as_str(), "loading");
}

#[test]
fn positions_split_into_an_edge_and_a_side() {
    let position = ToastPosition::named("bottom-right").expect("a position");
    assert_eq!(position, ToastPosition::default());
    assert_eq!(position.y(), "bottom");
    assert_eq!(position.x(), "right");
    assert_eq!(ToastPosition::TopCenter.as_str(), "top-center");
    assert_eq!(ToastPosition::named("middle"), None);
}

#[test]
fn a_kind_finds_its_class() {
    let names = ToastClassNames {
        success: Some("is-success".into()),
        default: Some("is-plain".into()),
        ..ToastClassNames::default()
    };
    assert_eq!(names.of_kind(Some(ToastType::Success)), Some("is-success"));
    assert_eq!(names.of_kind(None), Some("is-plain"));
    assert_eq!(names.of_kind(Some(ToastType::Error)), None);
}

#[test]
fn a_system_theme_follows_the_system() {
    assert_eq!(ToasterTheme::Light.name(true), "light");
    assert_eq!(ToasterTheme::Dark.name(false), "dark");
    assert_eq!(ToasterTheme::System.name(true), "dark");
    assert_eq!(ToasterTheme::System.name(false), "light");
}
