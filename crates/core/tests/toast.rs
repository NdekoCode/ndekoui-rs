use ndekoui_core::toast::{
    Created, Dismissal, HasToastId, ToastClassNames, ToastHistory, ToastId, ToastPosition,
    ToastType, ToasterTheme, class_key,
};
/// A toast as a flavour keeps it: an id and a title.
#[derive(Clone, Debug, PartialEq)]
struct Record {
    id: ToastId,
    title: &'static str,
}

impl HasToastId for Record {
    fn toast_id(&self) -> &ToastId {
        &self.id
    }
}

fn record(id: &ToastId, title: &'static str) -> Record {
    Record {
        id: id.clone(),
        title,
    }
}

fn create(
    history: &mut ToastHistory<Record>,
    id: &ToastId,
    title: &'static str,
) -> Created<Record> {
    history.create(id, |_| record(id, title))
}

fn titles(records: &[Record]) -> Vec<&'static str> {
    let mut titles = Vec::new();
    for record in records {
        titles.push(record.title);
    }
    titles
}

#[test]
fn ids_count_from_one_unless_the_caller_gives_one() {
    let mut history = ToastHistory::<Record>::default();
    let first = history.id_for(None);
    let given = history.id_for(Some(ToastId::from("saved")));
    let empty = history.id_for(Some(ToastId::from("")));
    let zero = history.id_for(Some(ToastId::from(0)));
    assert_eq!(first, ToastId::Number(1));
    assert_eq!(given, ToastId::from("saved"));
    assert_eq!(empty, ToastId::Number(2));
    assert_eq!(zero, ToastId::Number(0));
    assert_eq!(first.to_string(), "1");
}

#[test]
fn a_new_id_adds_a_toast_and_a_known_one_updates_it() {
    let mut history = ToastHistory::<Record>::default();
    let id = history.id_for(None);
    let added = create(&mut history, &id, "Exporting");
    assert_eq!(added.record.title, "Exporting");
    assert!(!added.cancels_dismissal);
    let updated = history.create(&id, |existing| {
        let existing = existing.expect("the toast is still shown");
        assert_eq!(existing.title, "Exporting");
        record(&id, "Exported")
    });
    assert_eq!(updated.record.title, "Exported");
    assert_eq!(titles(&history.shown()), ["Exported"]);
}

#[test]
fn dismissing_one_toast_waits_for_the_next_frame() {
    let mut history = ToastHistory::<Record>::default();
    let id = history.id_for(None);
    create(&mut history, &id, "Saved");
    let first = history.dismiss(Some(id.clone()));
    assert_eq!(
        first,
        Dismissal::Next {
            id: id.clone(),
            replaces_pending: false
        }
    );
    let again = history.dismiss(Some(id.clone()));
    assert_eq!(
        again,
        Dismissal::Next {
            id: id.clone(),
            replaces_pending: true
        }
    );
    assert!(history.shown().is_empty());
}

#[test]
fn creating_a_toast_its_dismissal_still_waits_for_keeps_it() {
    let mut history = ToastHistory::<Record>::default();
    let id = ToastId::from("copied");
    create(&mut history, &id, "Copied");
    history.dismiss(Some(id.clone()));
    let created = history.create(&id, |existing| {
        assert!(existing.is_some(), "an update of the toast still shown");
        record(&id, "Copied again")
    });
    assert!(created.cancels_dismissal);
    assert_eq!(titles(&history.shown()), ["Copied again"]);
}

#[test]
fn a_dismissed_id_starts_a_new_toast() {
    let mut history = ToastHistory::<Record>::default();
    let id = ToastId::from("copied");
    create(&mut history, &id, "Copied");
    history.dismiss(Some(id.clone()));
    history.dismissal_sent(&id);
    let created = history.create(&id, |existing| {
        assert!(existing.is_none(), "the dismissed toast is gone");
        record(&id, "Copied again")
    });
    assert!(!created.cancels_dismissal);
    assert_eq!(titles(history.all()), ["Copied again"]);
}

#[test]
fn dismissing_every_toast_names_the_shown_ones() {
    let mut history = ToastHistory::<Record>::default();
    let first = history.id_for(None);
    let second = history.id_for(None);
    create(&mut history, &first, "First");
    create(&mut history, &second, "Second");
    history.dismiss(Some(first.clone()));
    let dismissal = history.dismiss(None);
    assert_eq!(dismissal, Dismissal::All(vec![second]));
    assert!(history.shown().is_empty());
}

#[test]
fn the_history_drops_old_dismissed_toasts_past_a_hundred() {
    let mut history = ToastHistory::<Record>::default();
    let kept = history.id_for(None);
    create(&mut history, &kept, "Kept");
    let dropped = history.id_for(None);
    create(&mut history, &dropped, "Dropped");
    history.dismiss(Some(dropped));
    for _ in 0..99 {
        let id = history.id_for(None);
        create(&mut history, &id, "Later");
    }
    assert_eq!(history.all().len(), 100);
    let still_kept = history.all()[0].title;
    let next = history.all()[1].title;
    assert_eq!(still_kept, "Kept");
    assert_eq!(next, "Later");
}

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
