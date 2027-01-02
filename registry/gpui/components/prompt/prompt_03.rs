use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, ChevronsUpDownIcon, MinusIcon, SearchIcon, XIcon};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_presence, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{hold, key_delay_of, prefixes_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::recipes::menu_label;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTileSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dialog::{Dialog, DialogContent, DialogTitle, DialogTrigger};
use crate::components::ui::drawn_check::DrawnCheck;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{
    Align, InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverContent,
    PopoverTitle, PopoverTrigger,
};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

use super::parts::lab_tile::LabTile;
use super::parts::labs::{
    CAPABILITIES, Capability, LABS, Lab, LabId, MODELS, ModelOption, Tier, capability_label_of,
    context_label_of, lab_of, model_of, price_word_of, speed_word_of,
};
use super::parts::marked::{Marked, includes_query};
use super::parts::option_list::wrapped_index_of;
use super::parts::use_active_row::use_active_row_in_view;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PickerSurface {
    Popover,
    Dialog,
    Inline,
}

const HIGHLIGHT_TRAVEL: Transition = Transition::spring(0.22, 0.0);

const TIERS: [Tier; 3] = [Tier::One, Tier::Two, Tier::Three];

const START_MODEL: &str = "claude-sonnet";

const DEMO_SEARCH: &str = "gem";

fn trigger_look() -> Look {
    Look::new().gap_2().pl_2p5().pr_2()
}

fn highlight_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .absolute()
        .inset_0()
        .rounded(theme().radius_md)
}

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .cursor_default()
        .items_start()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_2()
}

fn highlight_travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    HIGHLIGHT_TRAVEL
}

fn speed_bar_height_of(tier: Tier) -> Look {
    match tier {
        Tier::One => Look::new().h_1p5(),
        Tier::Two => Look::new().h_2p5(),
        Tier::Three => Look::new().h_3p5(),
    }
}

fn surface_of(chosen: Option<PickerSurface>, is_wide: bool) -> PickerSurface {
    if let Some(surface) = chosen {
        return surface;
    }
    if is_wide {
        return PickerSurface::Popover;
    }
    PickerSurface::Dialog
}

fn bar_tone_of(is_filled: bool) -> Look {
    if is_filled {
        return Look::new().bg(theme().foreground.opacity(0.7));
    }
    Look::new().bg(theme().foreground.opacity(0.15))
}

fn bar_look_of(tier: Tier, speed: Tier) -> Look {
    let is_filled = tier <= speed;
    let height = speed_bar_height_of(tier);
    let tone = bar_tone_of(is_filled);
    cn([Look::new().w(px(3.0)).rounded(px(1.0)), height, tone])
}

struct SpeedBars {
    key: Key,
    speed: Tier,
}

component!(SpeedBars);

impl SpeedBars {
    #[track_caller]
    pub fn new(speed: Tier) -> Self {
        Self {
            key: Key::here(),
            speed,
        }
    }
}

impl RenderOnce for SpeedBars {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { speed, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(
                div()
                    .look(Look::new().flex().h_3p5().items_end().gap_px())
                    .data("aria-hidden", true)
                    .children(
                        TIERS
                            .into_iter()
                            .map(|tier| div().look(bar_look_of(tier, speed))),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(speed_word_of(speed)),
            )
    }
}

fn price_tone_of(is_paid: bool) -> Look {
    if is_paid {
        return Look::new().text_color(theme().foreground.opacity(0.8));
    }
    Look::new().text_color(theme().foreground.opacity(0.2))
}

struct PriceMarks {
    key: Key,
    price: Tier,
}

component!(PriceMarks);

impl PriceMarks {
    #[track_caller]
    pub fn new(price: Tier) -> Self {
        Self {
            key: Key::here(),
            price,
        }
    }
}

impl RenderOnce for PriceMarks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { price, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .line_height(relative(1.0)),
            )
            .child(
                div()
                    .look(Look::new().flex())
                    .data("aria-hidden", true)
                    .children(
                        TIERS
                            .into_iter()
                            .map(|tier| div().look(price_tone_of(tier <= price)).child("$")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(price_word_of(price)),
            )
    }
}

struct CapabilityChips {
    key: Key,
    model: ModelOption,
}

component!(CapabilityChips);

impl CapabilityChips {
    #[track_caller]
    pub fn new(model: ModelOption) -> Self {
        Self {
            key: Key::here(),
            model,
        }
    }
}

impl RenderOnce for CapabilityChips {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { model, .. } = self;

        div().look(Look::new().flex().flex_wrap().gap_1()).children(
            model.capabilities.iter().copied().map(|capability| {
                Badge::new()
                    .look(
                        Look::new()
                            .h(px(18.0))
                            .px_1p5()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::NORMAL),
                    )
                    .variant(BadgeVariant::Secondary)
                    .child(capability_label_of(capability))
            }),
        )
    }
}

struct ModelFacts {
    key: Key,
    model: ModelOption,
}

component!(ModelFacts);

impl ModelFacts {
    #[track_caller]
    pub fn new(model: ModelOption) -> Self {
        Self {
            key: Key::here(),
            model,
        }
    }
}

impl RenderOnce for ModelFacts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { model, .. } = self;

        let context = context_label_of(model.context_tokens);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_2p5()
                    .gap_y_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                html::inline()
                    .look(Look::new().tabular())
                    .child(context)
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(" tokens of context"),
                    ),
            )
            .child(SpeedBars::new(model.speed))
            .child(PriceMarks::new(model.price))
    }
}

fn matches_model(model: &ModelOption, query: &str) -> bool {
    let lab = lab_of(model.lab);
    let mut words = vec![model.name, lab.name];
    let capability_words = model
        .capabilities
        .iter()
        .map(|capability| capability_label_of(*capability));
    words.extend(capability_words);
    let text = words.join(" ");
    includes_query(&text, query)
}

fn models_of_lab(lab: LabId, query: &str) -> Vec<ModelOption> {
    let from_lab = MODELS.into_iter().filter(|model| model.lab == lab);
    let matching = from_lab.filter(|model| matches_model(model, query));
    matching.collect()
}

fn shown_labs_of(query: &str) -> Vec<Lab> {
    let shown = LABS.into_iter().filter(|lab| {
        let models = models_of_lab(lab.id, query);
        !models.is_empty()
    });
    shown.collect()
}

fn visible_of(query: &str) -> Vec<ModelOption> {
    let mut flat = Vec::new();
    for lab in LABS {
        let models = models_of_lab(lab.id, query);
        flat.extend(models);
    }
    flat
}

fn active_of(visible: &[ModelOption], active_id: &str) -> Option<ModelOption> {
    let found = visible.iter().find(|model| model.id == active_id);
    let first = visible.first();
    found.or(first).copied()
}

fn compare_other_of(
    active: Option<ModelOption>,
    picked: ModelOption,
    visible: &[ModelOption],
) -> Option<ModelOption> {
    if let Some(active) = active {
        let is_other = active.id != picked.id;
        if is_other {
            return Some(active);
        }
    }
    let found = visible.iter().find(|model| model.id != picked.id);
    found.copied()
}

struct HasMark {
    key: Key,
    has: bool,
    label: &'static str,
}

component!(HasMark);

impl HasMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            has: false,
            label: "",
        }
    }

    pub fn has(mut self, has: bool) -> Self {
        self.has = has;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for HasMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { has, label, .. } = self;

        if has {
            return div()
                .look(Look::new().text_color(theme().success_foreground).flex())
                .child(
                    CheckIcon::new()
                        .look(Look::new().size_3p5())
                        .stroke_width(2.25),
                )
                .child(
                    div()
                        .look(Look::new().sr_only())
                        .child(format!("{label}: yes")),
                )
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground.opacity(0.5))
                    .flex(),
            )
            .child(MinusIcon::new().look(Look::new().size_3p5()))
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!("{label}: no")),
            )
            .into_any_element()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Fact {
    Context,
    Speed,
    Price,
    Has(Capability),
}

fn fact_label_of(fact: Fact) -> &'static str {
    match fact {
        Fact::Context => "Context",
        Fact::Speed => "Speed",
        Fact::Price => "Price",
        Fact::Has(capability) => capability_label_of(capability),
    }
}

fn facts_of() -> Vec<Fact> {
    let mut facts = vec![Fact::Context, Fact::Speed, Fact::Price];
    let capabilities = CAPABILITIES.into_iter().map(Fact::Has);
    facts.extend(capabilities);
    facts
}

struct FactCell {
    key: Key,
    fact: Fact,
    model: ModelOption,
}

component!(FactCell);

impl FactCell {
    #[track_caller]
    pub fn new(fact: Fact, model: ModelOption) -> Self {
        Self {
            key: Key::here(),
            fact,
            model,
        }
    }
}

impl RenderOnce for FactCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { fact, model, .. } = self;

        match fact {
            Fact::Context => {
                let context = context_label_of(model.context_tokens);
                html::table_cell()
                    .look(Look::new().text_color(theme().foreground).tabular())
                    .child(context)
                    .into_any_element()
            }
            Fact::Speed => html::table_cell()
                .child(SpeedBars::new(model.speed))
                .into_any_element(),
            Fact::Price => html::table_cell()
                .child(PriceMarks::new(model.price))
                .into_any_element(),
            Fact::Has(capability) => {
                let has = model.capabilities.contains(&capability);
                let label = capability_label_of(capability);
                html::table_cell()
                    .child(HasMark::new().has(has).label(label))
                    .into_any_element()
            }
        }
    }
}

fn caption_of(picked: ModelOption, other: Option<ModelOption>) -> String {
    let other_name = other.map(|model| model.name);
    let other_name = other_name.unwrap_or("another model");
    format!("Compare {} with {other_name}", picked.name)
}

fn lead_of(index: usize) -> &'static str {
    match index {
        0 => "Current",
        1 => "Looking at",
        _ => "",
    }
}

fn columns_of(picked: ModelOption, other: Option<ModelOption>) -> Vec<ModelOption> {
    let mut columns = vec![picked];
    columns.extend(other);
    columns
}

struct CompareTable {
    key: Key,
    picked: ModelOption,
    other: Option<ModelOption>,
}

component!(CompareTable);

impl CompareTable {
    #[track_caller]
    pub fn new(picked: ModelOption) -> Self {
        Self {
            key: Key::here(),
            picked,
            other: None,
        }
    }

    pub fn other(mut self, other: ModelOption) -> Self {
        self.other = Some(other);
        self
    }
}

impl RenderOnce for CompareTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { picked, other, .. } = self;

        let caption = caption_of(picked, other);
        let columns = columns_of(picked, other);
        let facts = facts_of();
        html::table()
            .data("table-fixed", true)
            .look(Look::new().w_full().text_xs().line_height(rems(1.0)))
            .child(html::caption().look(Look::new().sr_only()).child(caption))
            .child(
                html::table_part().child(
                    html::table_row()
                        .child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .w_24()
                                        .pb_2()
                                        .text_left()
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child(div().look(Look::new().sr_only()).child("Fact")),
                        )
                        .children(columns.iter().copied().enumerate().map(|(index, model)| {
                            html::table_cell()
                                .key(index)
                                .look(
                                    Look::new()
                                        .pb_2()
                                        .text_left()
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .block()
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child(lead_of(index)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_center().gap_1p5())
                                        .child(LabTile::new(model.lab).size(BrandTileSize::Sm))
                                        .child(
                                            div().look(Look::new().truncate()).child(
                                                Swap::new()
                                                    .swap_key(model.id)
                                                    .content(move || model.name),
                                            ),
                                        ),
                                )
                        })),
                ),
            )
            .child(
                html::table_part()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .children(facts.into_iter().map(|fact| {
                        html::table_row()
                            .look(Look::new().h_7())
                            .child(
                                html::table_cell()
                                    .look(Look::new().text_left().font_weight(FontWeight::NORMAL))
                                    .child(fact_label_of(fact)),
                            )
                            .children(
                                columns
                                    .iter()
                                    .copied()
                                    .enumerate()
                                    .map(|(index, model)| FactCell::new(fact, model).key(index)),
                            )
                    })),
            )
    }
}

fn results_line_of(count: usize, query: &str) -> String {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if count == 0 {
        return format!("No model matches “{trimmed}”");
    }
    count_of(count, "model", None)
}

fn panel_width_of(is_comparing: bool, layout: PickerSurface) -> Look {
    let is_side = layout == PickerSurface::Popover;
    if !is_side {
        return Look::new().w_full();
    }
    if is_comparing {
        return Look::new().w(rems(40.0)).max_w(vw(100.0) + px(-32.0));
    }
    Look::new().w(rems(22.0)).max_w(vw(100.0) + px(-32.0))
}

fn header_look_of(layout: PickerSurface) -> Look {
    let has_close_button = layout == PickerSurface::Dialog;
    let room = close_room_of(has_close_button);
    cn([
        Look::new()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .px_3()
            .pt_3()
            .pb_2(),
        room,
    ])
}

fn close_room_of(has_close_button: bool) -> Look {
    if has_close_button {
        return Look::new().pr_12();
    }
    Look::new()
}

fn body_look_of(layout: PickerSurface) -> Look {
    let is_side = layout == PickerSurface::Popover;
    let direction = column_of(is_side);
    cn([Look::new().flex().min_h_0(), direction])
}

fn column_of(is_side: bool) -> Look {
    if is_side {
        return Look::new();
    }
    Look::new().flex_col()
}

fn compare_look_of(layout: PickerSurface) -> Look {
    let is_side = layout == PickerSurface::Popover;
    let side = side_column_of(is_side);
    cn([
        Look::new()
            .bg(theme().foreground.opacity(0.025))
            .m_1p5()
            .mt_0()
            .rounded(theme().radius_lg)
            .p_3()
            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
        side,
    ])
}

fn side_column_of(is_side: bool) -> Look {
    if is_side {
        return Look::new().w(rems(17.0)).flex_shrink_0().self_start();
    }
    Look::new()
}

fn size_axis_of(layout: PickerSurface) -> SizeAxis {
    if layout == PickerSurface::Popover {
        return SizeAxis::Both;
    }
    SizeAxis::Height
}

fn option_id_of(base_id: &str, model_id: &str) -> String {
    format!("{base_id}-option-{model_id}")
}

fn step_of(key: &WebKey) -> isize {
    match key {
        WebKey::ArrowDown => 1,
        WebKey::ArrowUp => -1,
        _ => 0,
    }
}

#[derive(Clone, PartialEq)]
struct PanelActions {
    move_by: Callback<isize>,
    highlight: Callback<&'static str>,
    search: Callback<String>,
    pick_highlighted: Callback<()>,
    compare: Callback<bool>,
}

#[derive(Clone, Copy, PartialEq)]
struct ModelPickerHandle {
    actions: CopyValue<Option<PanelActions>>,
}

impl ModelPickerHandle {
    fn act(&self, run: impl FnOnce(PanelActions)) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        run(actions);
    }
}

#[track_caller]
fn use_picker_handle(window: &mut Window, cx: &mut App) -> ModelPickerHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    ModelPickerHandle { actions }
}

struct Highlight {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(highlight_look())
            .data("aria-hidden", true)
            .carried(mark)
    }
}

struct ModelRow {
    key: Key,
    model: ModelOption,
    option_id: String,
    is_active: bool,
    is_picked: bool,
    query: String,
    highlight: TravelGroup,
    travel: Transition,
    on_activate: EventHandler<&'static str>,
    on_pick: EventHandler<&'static str>,
}

component!(ModelRow);

impl ModelRow {
    #[track_caller]
    pub fn new(model: ModelOption, highlight: TravelGroup, travel: Transition) -> Self {
        Self {
            key: Key::here(),
            model,
            option_id: String::new(),
            is_active: false,
            is_picked: false,
            query: String::new(),
            highlight,
            travel,
            on_activate: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn option_id(mut self, option_id: impl Into<String>) -> Self {
        self.option_id = option_id.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn on_activate(mut self, on_activate: impl Fn(&'static str) + 'static) -> Self {
        self.on_activate = Callback::new(on_activate);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ModelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            model,
            option_id,
            is_active,
            is_picked,
            query,
            highlight,
            travel,
            on_activate,
            on_pick,
            ..
        } = self;

        let model_id = model.id;
        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_at_rest = !has_rendered.cloned();
        html::tag()
            .look(row_look())
            .id(option_id)
            .role(Role::ListBoxOption)
            .aria_selected(is_active)
            .on_pointer_move({
                let model_id = model_id;
                move |_| on_activate.call(model_id)
            })
            .on_mouse_down(move |_: ClickEvent| prevent_default())
            .on_click(move |_| on_pick.call(model_id))
            .when(is_active, |parent| {
                parent.child(Highlight::new(highlight, travel))
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex_shrink_0()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(Marked::new().text(model.name.to_string()).query(query)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(model.hint),
                            ),
                    )
                    .child(ModelFacts::new(model))
                    .child(CapabilityChips::new(model)),
            )
            .when(is_picked, |parent| {
                parent.child(
                    DrawnCheck::new()
                        .look(Look::new().relative().mt_0p5())
                        .label("Current model")
                        .starts_at_rest(starts_at_rest),
                )
            })
    }
}

struct ModelGroupRows {
    key: Key,
    lab: Lab,
    base_id: String,
    picked_id: &'static str,
    active_id: Option<&'static str>,
    query: String,
    highlight: TravelGroup,
    travel: Transition,
    on_activate: EventHandler<&'static str>,
    on_pick: EventHandler<&'static str>,
}

component!(ModelGroupRows);

impl ModelGroupRows {
    #[track_caller]
    pub fn new(lab: Lab, highlight: TravelGroup, travel: Transition) -> Self {
        Self {
            key: Key::here(),
            lab,
            base_id: String::new(),
            picked_id: "",
            active_id: None,
            query: String::new(),
            highlight,
            travel,
            on_activate: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn base_id(mut self, base_id: impl Into<String>) -> Self {
        self.base_id = base_id.into();
        self
    }

    pub fn picked_id(mut self, picked_id: &'static str) -> Self {
        self.picked_id = picked_id;
        self
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = Some(active_id);
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn on_activate(mut self, on_activate: impl Fn(&'static str) + 'static) -> Self {
        self.on_activate = Callback::new(on_activate);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ModelGroupRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lab,
            base_id,
            picked_id,
            active_id,
            query,
            highlight,
            travel,
            on_activate,
            on_pick,
            ..
        } = self;

        let heading_id = format!("{base_id}-lab-{}", lab.id.key());
        let heading_look = cn([menu_label(), Look::new().flex().items_center().gap_1p5()]);
        let models = models_of_lab(lab.id, &query);
        div()
            .look(Look::new())
            .role(Role::Group)
            .child(
                html::tag()
                    .look(heading_look)
                    .id(heading_id)
                    .child(LabTile::new(lab.id).size(BrandTileSize::Sm))
                    .child(lab.name),
            )
            .children(models.into_iter().map(|model| {
                ModelRow::new(model, highlight, travel)
                    .key(model.id)
                    .option_id(option_id_of(&base_id, model.id))
                    .is_active(active_id == Some(model.id))
                    .is_picked(picked_id == model.id)
                    .query(query.clone())
                    .on_activate({
                        let on_activate = on_activate.clone();
                        move |event| on_activate.call(event)
                    })
                    .on_pick({
                        let on_pick = on_pick.clone();
                        move |event| on_pick.call(event)
                    })
            }))
    }
}

struct ModelPanel {
    key: Key,
    picked_id: &'static str,
    on_pick: EventHandler<&'static str>,
    layout: PickerSurface,
    search_id: String,
    handle: ModelPickerHandle,
    is_demonstrated: bool,
}

component!(ModelPanel);

impl ModelPanel {
    #[track_caller]
    pub fn new(layout: PickerSurface, handle: ModelPickerHandle) -> Self {
        Self {
            key: Key::here(),
            picked_id: "",
            on_pick: Callback::new(|_| {}),
            layout,
            search_id: String::new(),
            handle,
            is_demonstrated: false,
        }
    }

    pub fn picked_id(mut self, picked_id: &'static str) -> Self {
        self.picked_id = picked_id;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn search_id(mut self, search_id: impl Into<String>) -> Self {
        self.search_id = search_id.into();
        self
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }
}

impl RenderOnce for ModelPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            picked_id,
            on_pick,
            layout,
            search_id,
            handle,
            is_demonstrated,
            ..
        } = self;

        let query = use_signal(window, cx, String::new);
        let active_id = use_signal(window, cx, || picked_id);
        let is_comparing = use_signal(window, cx, || false);
        let base_id = use_id(window, cx);
        let list_id = format!("{base_id}-list");
        let highlight = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel = highlight_travel_of(should_reduce_motion());
        let typed = query.cloned();
        let visible = visible_of(&typed);
        let shown_labs = shown_labs_of(&typed);
        let active = active_of(&visible, active_id());
        let active_model_id = active.map(|model| model.id);
        let active_option_id = active.map(|model| option_id_of(&base_id, model.id));
        let picked = model_of(picked_id);
        let other = compare_other_of(active, picked, &visible);
        let is_empty = visible.is_empty();
        let results = results_line_of(visible.len(), &typed);
        let spoken = spoken_unless(is_demonstrated, &results).to_string();
        let width = panel_width_of(is_comparing(), layout);
        let panel_look = cn([Look::new().flex().flex_col(), width]);
        use_active_row_in_view(window, cx, &list_id, active_option_id.clone());
        let scrolled_list = list_id.clone();
        let change_query = {
            let query = query.clone();
            move |next: String| {
                query.set(next);
                page::scroll_to_top_id(&scrolled_list.clone());
            }
        };
        let focused_field = search_id.clone();
        let clear_search = {
            let query = query.clone();
            move || {
                query.set(String::new());
                page::focus_id(&focused_field.clone());
            }
        };
        let move_callback = use_callback(window, cx, {
            let active_id = active_id.clone();
            let query = query.clone();
            move |step: isize| {
                let typed = query.peek().clone();
                let shown = visible_of(&typed);
                let current = active_of(&shown, *active_id.peek());
                let current_id = current.map(|model| model.id);
                let current_index = shown.iter().position(|model| Some(model.id) == current_id);
                let Some(next_index) = wrapped_index_of(current_index, step, shown.len()) else {
                    return;
                };
                let next = shown[next_index];
                active_id.set(next.id);
            }
        });
        let pick_callback = use_callback(window, cx, {
            let active_id = active_id.clone();
            let on_pick = on_pick.clone();
            move |()| {
                let typed = query.peek().clone();
                let shown = visible_of(&typed);
                let Some(model) = active_of(&shown, *active_id.peek()) else {
                    return;
                };
                on_pick.call(model.id);
            }
        });
        let highlight_callback = use_callback(window, cx, {
            let active_id = active_id.clone();
            move |id: &'static str| active_id.set(id)
        });
        let search_callback = use_callback(window, cx, move |next: String| change_query(next));
        let compare_callback = use_callback(window, cx, {
            let is_comparing = is_comparing.clone();
            move |is_on: bool| is_comparing.set(is_on)
        });
        let kept = handle.actions;
        kept.set(Some(PanelActions {
            move_by: move_callback.clone(),
            highlight: highlight_callback,
            search: search_callback.clone(),
            pick_highlighted: pick_callback.clone(),
            compare: compare_callback,
        }));
        use_drop(window, cx, move || {
            let kept = handle.actions;
            let _ = kept.try_write().map(|mut actions| *actions = None);
        });
        let handle_search_keys = move |event: KeyDownEvent| {
            let key = html::key_of(&event);
            let step = step_of(&key);
            if step != 0 {
                prevent_default();
                move_callback.call(step);
                return;
            }
            if key == WebKey::Enter {
                prevent_default();
                pick_callback.call(());
            }
        };
        let labs = shown_labs.into_iter().map(|lab| (lab.id.key(), lab));
        AnimatedSize::new()
            .axis(size_axis_of(layout))
            .child(
                div()
                    .look(panel_look)
                    .child(
                        div()
                            .look(header_look_of(layout))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Choose a model"),
                            )
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .cursor_pointer()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Compare")
                                    .child(
                                        Switch::new().checked(is_comparing()).on_checked_change({
                                            let is_comparing = is_comparing.clone();
                                            move |checked: bool| is_comparing.set(checked)
                                        }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().px_3().pb_2())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .left(rems(1.375))
                                        .top_4()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .id(search_id.clone())
                                    .role(Role::ComboBox)
                                    .aria_expanded(true)
                                    .aria_label("Search models")
                                    .value(typed.clone())
                                    .on_value_change(move |next: String| search_callback.call(next))
                                    .on_key_down(handle_search_keys)
                                    .placeholder("Search by name, lab or skill"),
                            ),
                    )
                    .child(
                        div()
                            .look(body_look_of(layout))
                            .child(
                                div().look(Look::new().min_w_0().flex_1()).child(
                                    html::tag()
                                        .look(
                                            Look::new()
                                                .relative()
                                                .max_h_72()
                                                .overflow_y_scroll()
                                                .px_1p5()
                                                .pb_1p5(),
                                        )
                                        .id(list_id.clone())
                                        .role(Role::ListBox)
                                        .aria_label("Models")
                                        .children(labs.map(|(lab_key, lab)| {
                                            ModelGroupRows::new(lab, highlight, travel)
                                                .key(lab_key)
                                                .base_id(base_id.clone())
                                                .picked_id(picked_id)
                                                .when_some(active_model_id, |parent, active_id| {
                                                    parent.active_id(active_id)
                                                })
                                                .query(typed.clone())
                                                .on_activate({
                                                    let active_id = active_id.clone();
                                                    move |id: &'static str| active_id.set(id)
                                                })
                                                .on_pick({
                                                    let on_pick = on_pick.clone();
                                                    move |event| on_pick.call(event)
                                                })
                                        }))
                                        .when(is_empty, |parent| {
                                            parent.child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .flex_col()
                                                            .items_center()
                                                            .gap_2()
                                                            .px_4()
                                                            .py_6()
                                                            .text_center(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(results),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .r#type("button")
                                                            .variant(ButtonVariant::Outline)
                                                            .size(ButtonSize::Sm)
                                                            .on_click(move |_| clear_search())
                                                            .child(XIcon::new())
                                                            .child("Clear the search"),
                                                    ),
                                            )
                                        }),
                                ),
                            )
                            .when(is_comparing(), |parent| {
                                parent.child(
                                    div().look(compare_look_of(layout)).child(
                                        CompareTable::new(picked)
                                            .when_some(other, |parent, other| parent.other(other)),
                                    ),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_3()
                                    .pt_1()
                                    .pb_3()
                                    .text_size(px(11.0)),
                            )
                            .child("Context, speed and price are illustrative"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
    }
}

struct TriggerFace {
    key: Key,
    model: ModelOption,
}

roots!(TriggerFace);

impl TriggerFace {
    #[track_caller]
    pub fn new(model: ModelOption) -> Self {
        Self {
            key: Key::here(),
            model,
        }
    }
}

impl RenderRoots for TriggerFace {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { model, .. } = self;

        Roots::new()
            .child(LabTile::new(model.lab))
            .child(WordRoll::new().text(model.name.to_string()))
            .child(
                ChevronsUpDownIcon::new()
                    .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
            )
    }
}

fn trigger_label_of(model: ModelOption) -> String {
    format!("Model: {}, change", model.name)
}

struct ModelPicker {
    key: Key,
    value: &'static str,
    on_value_change: EventHandler<&'static str>,
    opens_as: Option<PickerSurface>,
    handle: ModelPickerHandle,
    is_demonstrated: bool,
}

component!(ModelPicker);

impl ModelPicker {
    #[track_caller]
    pub fn new(handle: ModelPickerHandle) -> Self {
        Self {
            key: Key::here(),
            value: "",
            on_value_change: Callback::new(|_| {}),
            opens_as: None,
            handle,
            is_demonstrated: false,
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn opens_as(mut self, opens_as: PickerSurface) -> Self {
        self.opens_as = Some(opens_as);
        self
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }
}

impl RenderOnce for ModelPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            opens_as,
            handle,
            is_demonstrated,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let is_inline_open = use_signal(window, cx, || true);
        let search_id = use_id(window, cx);
        let panel_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let inline_motion = row_presence_of(should_reduce_motion());
        let inline_presence = use_presence(window, cx, is_inline_open(), inline_motion);
        let is_wide = window.viewport_size().width >= WIDE_FROM;
        let surface = surface_of(opens_as, is_wide);
        let picked = model_of(value);
        let trigger_label = trigger_label_of(picked);
        let focus_id = search_id.clone();
        let focus_search = use_callback(window, cx, move |_: Option<InteractionType>| {
            let target_id = focus_id.clone();
            InitialFocusTarget::Element(target_id)
        });
        let pick = {
            let is_open = is_open.clone();
            move |model_id: &'static str| {
                on_value_change.call(model_id);
                is_open.set(false);
            }
        };
        let own_trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let own_trigger_look = cn([own_trigger_look, trigger_look()]);
        let panel = ModelPanel::new(surface, handle)
            .picked_id(value)
            .on_pick(pick)
            .search_id(search_id.clone())
            .is_demonstrated(is_demonstrated)
            .into_any_element();
        match surface {
            PickerSurface::Inline => div()
                .look(Look::new().flex().flex_col().gap_2())
                .child(
                    div().child(
                        Button::new()
                            .look(trigger_look())
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .aria_label(trigger_label)
                            .aria_expanded(is_inline_open())
                            .on_click(move |_| is_inline_open.toggle())
                            .children(TriggerFace::new(picked).roots(window, cx)),
                    ),
                )
                .when(inline_presence.is_mounted(), |parent| {
                    parent.child(
                        html::tag()
                            .look(cn([Look::new().overflow_hidden(), inline_presence.look()]))
                            .id(panel_id)
                            .role(Role::Group)
                            .aria_label("Choose a model")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .rounded(theme().radius_lg)
                                            .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                                    )
                                    .child(panel),
                            )
                            .carried(inline_presence),
                    )
                })
                .into_any_element(),
            PickerSurface::Dialog => Dialog::new()
                .open(is_open())
                .on_open_change(move |open: bool| is_open.set(open))
                .child(
                    DialogTrigger::new()
                        .look(own_trigger_look)
                        .aria_label(trigger_label)
                        .children(TriggerFace::new(picked).roots(window, cx)),
                )
                .child(
                    DialogContent::new()
                        .look(Look::new().max_w(rems(28.0)).p_0())
                        .initial_focus(Callback::new(move |event| focus_search.call(event)))
                        .content_look(Look::new().gap_0())
                        .animate_size(false)
                        .child(
                            DialogTitle::new()
                                .look(Look::new().sr_only())
                                .child("Choose a model"),
                        )
                        .child(panel),
                )
                .into_any_element(),
            PickerSurface::Popover => Popover::new()
                .open(is_open())
                .on_open_change(move |(open, _): (bool, OpenChangeReason)| is_open.set(open))
                .child(
                    PopoverTrigger::new()
                        .look(own_trigger_look)
                        .aria_label(trigger_label)
                        .children(TriggerFace::new(picked).roots(window, cx)),
                )
                .child(
                    PopoverContent::new()
                        .look(Look::new().w_auto().p_0())
                        .initial_focus(Callback::new(move |event| focus_search.call(event)))
                        .align(Align::Start)
                        .child(
                            PopoverTitle::new()
                                .look(Look::new().sr_only())
                                .child("Choose a model"),
                        )
                        .child(panel),
                )
                .into_any_element(),
        }
    }
}

fn surface_segments() -> Vec<Segment> {
    vec![
        Segment::new("inline", "Inline"),
        Segment::new("auto", "Auto"),
        Segment::new("popover", "Popover"),
        Segment::new("dialog", "Dialog"),
    ]
}

fn as_of(choice: &str) -> Option<PickerSurface> {
    match choice {
        "inline" => Some(PickerSurface::Inline),
        "popover" => Some(PickerSurface::Popover),
        "dialog" => Some(PickerSurface::Dialog),
        _ => None,
    }
}

fn summary_of(model: ModelOption) -> String {
    let lab = lab_of(model.lab);
    let context = context_label_of(model.context_tokens);
    format!("By {}, {context} context", lab.name)
}

fn steps_of(picker: ModelPickerHandle) -> Vec<AutoplayStep> {
    let move_down = {
        let picker = picker.clone();
        move || picker.act(|actions| actions.move_by.call(1))
    };
    let mut steps = vec![
        AutoplayStep::new(1400.0, move_down),
        AutoplayStep::new(520.0, move_down),
        AutoplayStep::new(520.0, move_down),
    ];
    let prefixes = prefixes_of(DEMO_SEARCH);
    for (index, typed) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, 900, 110) as f64;
        steps.push(AutoplayStep::new(after, {
            let picker = picker.clone();
            move || picker.act(|actions| actions.search.call(typed.clone()))
        }));
    }
    steps.extend([
        AutoplayStep::new(900.0, {
            let picker = picker.clone();
            move || picker.act(|actions| actions.pick_highlighted.call(()))
        }),
        AutoplayStep::new(1300.0, {
            let picker = picker.clone();
            move || picker.act(|actions| actions.search.call(String::new()))
        }),
        AutoplayStep::new(800.0, {
            let picker = picker.clone();
            move || picker.act(|actions| actions.compare.call(true))
        }),
        AutoplayStep::new(2200.0, move || {
            picker.act(|actions| actions.compare.call(false))
        }),
        AutoplayStep::new(600.0, hold),
    ]);
    steps
}

pub struct Prompt03 {
    key: Key,
}

component!(Prompt03);
ndekoui_gpui::default_new!(Prompt03);

#[allow(dead_code)]
impl Prompt03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model_id = use_signal(window, cx, || START_MODEL);
        let surface = use_signal(window, cx, || String::from("inline"));
        let picker = use_picker_handle(window, cx);
        let model = model_of(model_id());
        let summary = summary_of(model);
        let steps = steps_of(picker);
        let options = AutoplayOptions::new().loop_after(2400.0).on_reset({
            let model_id = model_id.clone();
            let picker = picker.clone();
            move || {
                model_id.set(START_MODEL);
                picker.act(|actions| actions.compare.call(false));
                picker.act(|actions| actions.search.call(String::new()));
                picker.act(|actions| actions.highlight.call(START_MODEL));
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let note = format!("{} picked", model.name);
        let spoken = spoken_unless(autoplay.is_autoplaying(), &note).to_string();
        let choice = surface.cloned();
        let opens_as = as_of(&choice);

        div()
            .look(cn([
                Look::new().flex().w_full().max_w_96().flex_col().gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .p_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Answers come from"),
                            )
                            .child(
                                div().child(
                                    ModelPicker::new(picker)
                                        .value(model_id())
                                        .on_value_change(move |id: &'static str| model_id.set(id))
                                        .when_some(opens_as, |parent, opens_as| {
                                            parent.opens_as(opens_as)
                                        })
                                        .is_demonstrated(autoplay.is_autoplaying()),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().text(summary)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_1p5()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Opens as"),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_64().max_w_full())
                            .value(choice)
                            .segments(surface_segments())
                            .on_value_change(move |next: String| surface.set(next))
                            .label("Opens as")
                            .item_look(Look::new().px_1p5()),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

const WIDE_FROM: Pixels = px(640.0);
