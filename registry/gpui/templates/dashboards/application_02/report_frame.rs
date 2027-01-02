use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, DownloadIcon, LoaderCircleIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

pub fn report_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

const FIRST_LOAD_MS: u64 = 900;

const UPDATE_MS: u64 = 450;

const EXPORTED_NOTICE_MS: u64 = 1600;

const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const NOTE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const NOTE_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const NOTE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        x: Some(-4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        x: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: NOTE_IN,
    delay: 0.0,
    exit_transition: NOTE_OUT,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: NOTE_IN,
    delay: 0.0,
    exit_transition: NOTE_OUT,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn note_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    NOTE_VARIANTS
}

fn load_delay_of(is_first_load: bool) -> u64 {
    if is_first_load {
        return FIRST_LOAD_MS;
    }
    UPDATE_MS
}

#[derive(Clone, Copy)]
pub struct SimulatedLoad<Query: 'static> {
    pub requested: Signal<Query>,
    pub loaded: Signal<Option<Query>>,
}

impl<Query> SimulatedLoad<Query>
where
    Query: Clone + PartialEq + 'static,
{
    pub fn is_first_load(&self) -> bool {
        let loaded = self.loaded.read();
        loaded.is_none()
    }

    pub fn is_updating(&self) -> bool {
        let requested = self.requested.cloned();
        let loaded = self.loaded.cloned();
        let Some(loaded) = loaded else {
            return false;
        };
        loaded != requested
    }
}

#[track_caller]
pub fn use_simulated_load<Query>(
    window: &mut Window,
    cx: &mut App,
    initial_query: Query,
) -> SimulatedLoad<Query>
where
    Query: Clone + PartialEq + 'static,
{
    let requested = use_signal(window, cx, || initial_query);
    let loaded = use_signal(window, cx, || None::<Query>);
    let is_first_load = use_memo(window, cx, {
        let loaded = loaded.clone();
        move || loaded.read().is_none()
    });
    use_cleanup_effect(window, cx, {
        let loaded = loaded.clone();
        let requested = requested.clone();
        move || {
            let query = requested.cloned();
            let first = is_first_load();
            let delay = load_delay_of(first);
            let timer = start_timeout(
                {
                    let loaded = loaded.clone();
                    move || loaded.set(Some(query))
                },
                delay,
            );
            on_cleanup(move || timer.clear());
        }
    });
    SimulatedLoad { requested, loaded }
}

#[derive(Clone, PartialEq)]
pub struct PeriodOption {
    pub id: &'static str,
    pub label: String,
}

pub struct ReportToolbar {
    key: Key,
    title: String,
    meta: String,
    children: Vec<AnyElement>,
}

component!(ReportToolbar);
ndekoui_gpui::default_new!(ReportToolbar);

#[allow(dead_code)]
impl ReportToolbar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            meta: String::new(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = meta.into();
        self
    }
}

impl ParentElement for ReportToolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ReportToolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            meta,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .px_4()
                    .py_3()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x_2()
                            .gap_y_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(meta),
                    ),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_2())
                    .children(children),
            )
    }
}

struct UpdatingNote {
    key: Key,
    is_updating: bool,
}

component!(UpdatingNote);

impl UpdatingNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_updating: false,
        }
    }

    pub fn is_updating(mut self, is_updating: bool) -> Self {
        self.is_updating = is_updating;
        self
    }
}

impl RenderOnce for UpdatingNote {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_updating, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = note_variants_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_updating, motion);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .role(Role::Status)
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new().flex().items_center().gap_1p5(),
                            presence.look(),
                        ]))
                        .child(
                            LoaderCircleIcon::new()
                                .look(Look::new().size_3p5().animate(Animation::Spin)),
                        )
                        .child("Updating")
                        .carried(presence),
                )
            })
    }
}

pub struct PeriodSwitch {
    key: Key,
    label: &'static str,
    options: &'static [PeriodOption],
    value: &'static str,
    is_updating: bool,
    on_value_change: EventHandler<&'static str>,
}

component!(PeriodSwitch);

#[allow(dead_code)]
impl PeriodSwitch {
    #[track_caller]
    pub fn new(options: &'static [PeriodOption]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            options,
            value: "",
            is_updating: false,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn is_updating(mut self, is_updating: bool) -> Self {
        self.is_updating = is_updating;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for PeriodSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            options,
            value,
            is_updating,
            on_value_change,
            ..
        } = self;

        let change_value = {
            let options = options;
            move |next_value: String| {
                let option = options.iter().find(|candidate| candidate.id == next_value);
                let Some(option) = option else {
                    return;
                };
                on_value_change.call(option.id);
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2(),
            )
            .child(
                Tabs::new()
                    .value(value)
                    .on_value_change(change_value)
                    .child(
                        TabsList::new()
                            .variant(TabsListVariant::Segmented)
                            .aria_label(label)
                            .children(options.iter().map(|option| {
                                TabsTab::new()
                                    .key(option.id)
                                    .value(option.id)
                                    .child(option.label.clone())
                            })),
                    ),
            )
            .child(UpdatingNote::new().is_updating(is_updating))
    }
}

fn export_glyph_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "exported";
    }
    "export"
}

fn export_glyph_icon(key: &str) -> AnyElement {
    match key {
        "exported" => CheckIcon::new().into_any_element(),
        _ => DownloadIcon::new().into_any_element(),
    }
}

fn export_label_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "Downloaded";
    }
    "Export CSV"
}

pub struct ExportButton {
    key: Key,
    disabled: bool,
    on_export: EventHandler<()>,
}

component!(ExportButton);
ndekoui_gpui::default_new!(ExportButton);

#[allow(dead_code)]
impl ExportButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            disabled: false,
            on_export: Callback::new(|_| {}),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_export(mut self, on_export: impl Fn(()) + 'static) -> Self {
        self.on_export = Callback::new(on_export);
        self
    }
}

impl RenderOnce for ExportButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            disabled,
            on_export,
            ..
        } = self;

        let is_exported = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion());
        let glyph = export_glyph_of(is_exported());
        let label = export_label_of(is_exported());
        let glyph_swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let label_swap = use_swap(window, cx, &label, |label: &&'static str| *label);
        let glyph_rows = glyph_swap.rows();
        let label_rows = label_swap.rows();
        use_cleanup_effect(window, cx, {
            let is_exported = is_exported.clone();
            move || {
                if !is_exported() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let is_exported = is_exported.clone();
                        move || is_exported.set(false)
                    },
                    EXPORTED_NOTICE_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        Button::new()
            .variant(ButtonVariant::Outline)
            .disabled(disabled)
            .on_click(move |_| {
                on_export.call(());
                is_exported.set(true);
            })
            .children(glyph_rows.into_iter().map(|row| {
                GlyphRow::new(row.presence, motion)
                    .key(row.key)
                    .glyph(row.item)
            }))
            .children(label_rows.into_iter().map(|row| {
                LabelRow::new(row.presence, motion)
                    .key(row.key)
                    .label(row.item)
            }))
    }
}

struct GlyphRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            glyph: "",
            presence,
            motion,
        }
    }

    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(export_glyph_icon(glyph))
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div().look(presence.look()).child(label).carried(presence)
    }
}

fn neutralized_cell_of(value: &str) -> String {
    let starts_like_formula = value.starts_with(FORMULA_PREFIXES);
    if starts_like_formula {
        return format!("'{value}");
    }
    value.to_string()
}

fn csv_cell_of(value: &str) -> String {
    let neutralized = neutralized_cell_of(value);
    let escaped = neutralized.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn csv_line_of(row: &[String]) -> String {
    let cells: Vec<String> = row.iter().map(|cell| csv_cell_of(cell)).collect();
    cells.join(",")
}

pub fn download_csv(file_name: &str, rows: &[Vec<String>]) {
    let lines: Vec<String> = rows.iter().map(|row| csv_line_of(row)).collect();
    let text = lines.join("\n");
    page::download(file_name.to_string(), text);
}
