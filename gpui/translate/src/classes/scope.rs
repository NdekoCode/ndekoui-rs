//! The classes of one state, folded into calls: `.hover(|look| look.bg(..))`.

use super::length::Expr;
use super::paint::{stop_list, tinted_shadow};
use super::text::float;
use super::variant::Level;

/// What a class adds to its state.
#[derive(Clone, Debug)]
pub enum Op {
    Call(Call),
    /// One piece of a call that several classes write together, such as a ring's width.
    Part {
        group: Group,
        key: &'static str,
        value: Expr,
    },
}

#[derive(Clone, Debug)]
pub struct Call {
    /// What the call sets: a second call for the same thing replaces the first.
    pub slot: String,
    /// Calls that overlap: `p` before `px` before `pt`, whatever the order of the classes.
    pub family: &'static str,
    pub rank: u8,
    pub expr: Expr,
    /// The margin that holds the length of `left: calc(50% - 8px)`.
    pub borrowed: Option<&'static str>,
}

/// The states that are about another element than the one holding the class.
const ELEMENTS: [&str; 8] = [
    "before(",
    "after(",
    "children_look(",
    "descendants(",
    "svg_look(",
    "svg_default(",
    "placeholder(",
    "selection(",
];

fn opens_element(open: &str) -> bool {
    ELEMENTS.iter().any(|element| open.starts_with(element))
}

/// The calls of one class in one state.
pub struct Written<'a> {
    pub class: &'a str,
    pub levels: Vec<Level>,
    pub ops: Vec<Op>,
}

impl Written<'_> {
    fn calls(&self) -> impl Iterator<Item = &Call> {
        self.ops.iter().filter_map(|op| match op {
            Op::Call(call) => Some(call),
            Op::Part { .. } => None,
        })
    }

    fn element(&self) -> Vec<&Level> {
        let levels = self.levels.iter();
        levels.filter(|level| opens_element(&level.open)).collect()
    }

    /// A gradient's colour without a direction, or a shadow's without a shadow, writes nothing.
    pub fn is_incomplete(&self, all: &[Self]) -> bool {
        self.ops.iter().any(|op| {
            let Op::Part { group, key, .. } = op else {
                return false;
            };
            let needed = match group {
                Group::Gradient => "angle",
                Group::Shadow => "name",
                _ => return false,
            };
            let is_whole = all
                .iter()
                .any(|other| other.is_seen_from(self) && other.has_part(*group, needed));
            *key != needed && !is_whole
        })
    }

    fn has_part(&self, group: Group, key: &str) -> bool {
        self.ops.iter().any(|op| match op {
            Op::Part {
                group: known,
                key: name,
                ..
            } => *known == group && *name == key,
            Op::Call(_) => false,
        })
    }

    /// The states that `Scope::chain` hands down: the outer ones, on the same element.
    fn is_seen_from(&self, inner: &Self) -> bool {
        inner.levels.starts_with(&self.levels) && inner.element() == self.element()
    }

    /// A margin borrowed by an inset is lost, or stays behind, when another class writes that
    /// margin or that side.
    pub fn is_disturbed(&self, all: &[Self]) -> bool {
        let mut borrowers = self.calls().filter(|call| call.borrowed.is_some());
        borrowers.any(|borrower| {
            let mut others = all.iter().filter(|other| {
                let is_same_element = other.element() == self.element();
                is_same_element && other.class != self.class
            });
            others.any(|other| {
                let has_same_state = other.levels == self.levels;
                other
                    .calls()
                    .any(|call| disturbs(call, borrower, has_same_state))
            })
        })
    }
}

fn disturbs(call: &Call, borrower: &Call, has_same_state: bool) -> bool {
    let margin = borrower.borrowed.unwrap_or_default();
    let is_across = matches!(margin, "ml" | "mr");
    let axis = if is_across { "mx" } else { "my" };
    let is_margin = [margin, axis, "m"].contains(&call.slot.as_str());
    let is_place = call.slot == borrower.slot || call.slot == "inset";
    let is_broader = call.rank < borrower.rank;
    let is_zero = call.expr.code.ends_with("_0()");
    let is_overridden = has_same_state && is_broader && (is_place || is_zero);
    (is_margin || is_place) && !is_overridden
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Group {
    Ring,
    RingOffset,
    InsetRing,
    Outline,
    Translate,
    Transition,
    Text,
    Shadow,
    Gradient,
    Space,
    Divide,
}

enum Entry {
    Call(Call),
    Group(Group),
}

#[derive(Default)]
pub struct Scope {
    open: String,
    rank: u32,
    entries: Vec<Entry>,
    parts: Vec<(Group, &'static str, Expr)>,
    children: Vec<Scope>,
}

impl Scope {
    pub fn at(&mut self, levels: &[Level]) -> &mut Self {
        let Some((first, rest)) = levels.split_first() else {
            return self;
        };
        let known = self
            .children
            .iter()
            .position(|child| child.open == first.open);
        let index = known.unwrap_or_else(|| {
            self.children.push(Self {
                open: first.open.clone(),
                rank: first.rank,
                ..Self::default()
            });
            self.children.len() - 1
        });
        self.children[index].at(rest)
    }

    pub fn add(&mut self, op: Op) {
        match op {
            Op::Call(call) => self.add_call(call),
            Op::Part { group, key, value } => self.add_part(group, key, value),
        }
    }

    fn add_call(&mut self, call: Call) {
        let has_narrower_twin = self.entries.iter().any(|entry| match entry {
            Entry::Call(known) => known.slot == call.slot && known.rank > call.rank,
            Entry::Group(_) => false,
        });
        if has_narrower_twin {
            return;
        }
        self.entries.retain(|entry| match entry {
            Entry::Call(known) => known.slot != call.slot,
            Entry::Group(_) => true,
        });
        let narrower = self.entries.iter().position(|entry| match entry {
            Entry::Call(known) => {
                let is_related = known.family == call.family && !call.family.is_empty();
                is_related && known.rank > call.rank
            }
            Entry::Group(_) => false,
        });
        let place = narrower.unwrap_or(self.entries.len());
        self.entries.insert(place, Entry::Call(call));
    }

    fn add_part(&mut self, group: Group, key: &'static str, value: Expr) {
        let is_known = self.parts.iter().any(|(known, ..)| *known == group);
        if !is_known {
            self.entries.push(Entry::Group(group));
        }
        self.parts
            .retain(|(known, name, _)| (*known, *name) != (group, key));
        self.parts.push((group, key, value));
    }

    fn part(&self, group: Group, key: &str) -> Option<&Expr> {
        let found = self
            .parts
            .iter()
            .find(|(known, name, _)| *known == group && *name == key);
        found.map(|(.., value)| value)
    }

    fn has_slot(&self, slot: &str) -> bool {
        self.entries.iter().any(|entry| match entry {
            Entry::Call(call) => call.slot == slot,
            Entry::Group(_) => false,
        })
    }

    /// The whole chain, from `Look::new()` or from the `look` a closure receives.
    pub fn chain(&self, start: &str, above: &[&Self]) -> String {
        let mut calls = Vec::new();
        let mut late_families = Vec::new();
        for entry in &self.entries {
            match entry {
                Entry::Call(call) => {
                    let mut expr = call.expr.clone();
                    // `.using(..)` runs last: what narrows it has to run after it.
                    let is_after_late = late_families.contains(&call.family);
                    expr.lazy = expr.lazy || is_after_late;
                    let has_family = !call.family.is_empty();
                    if expr.lazy && has_family {
                        late_families.push(call.family);
                    }
                    calls.push(expr);
                }
                Entry::Group(group) => self.group_calls(*group, above, &mut calls),
            }
        }
        let mut code = format!("{start}{}", joined(&calls));
        let mut children: Vec<&Self> = self.children.iter().collect();
        children.sort_by_key(|child| child.rank);
        let mut above = above.to_vec();
        above.push(self);
        for child in children {
            let is_other_element = opens_element(&child.open);
            let seen = if is_other_element {
                &[]
            } else {
                above.as_slice()
            };
            let inner = child.chain("look", seen);
            let is_empty = inner == "look";
            if is_empty {
                continue;
            }
            code.push_str(&format!(".{}|look| {inner})", child.open));
        }
        code
    }

    fn group_calls(&self, group: Group, above: &[&Self], calls: &mut Vec<Expr>) {
        match group {
            Group::Ring => self.width_and_color(group, "ring", calls),
            Group::RingOffset => self.width_and_color(group, "ring_offset", calls),
            Group::InsetRing => self.width_and_color(group, "inset_ring", calls),
            Group::Outline => self.width_and_color(group, "outline", calls),
            Group::Translate => self.translate(calls),
            Group::Transition => self.transition(above, calls),
            Group::Text => self.text(above, calls),
            Group::Shadow => self.shadow(above, calls),
            Group::Gradient => self.gradient(above, calls),
            Group::Space => self.space(above, calls),
            Group::Divide => self.divide(calls),
        }
    }

    fn width_and_color(&self, group: Group, method: &str, calls: &mut Vec<Expr>) {
        let width = self.part(group, "width");
        let color = self.part(group, "color");
        match (width, color) {
            (Some(width), Some(color)) => calls.push(Expr {
                code: format!("{method}({}, {})", width.code, color.code),
                lazy: width.lazy || color.lazy,
            }),
            (Some(width), None) => calls.push(wrapped(&format!("{method}_width"), width)),
            (None, Some(color)) => calls.push(wrapped(&format!("{method}_color"), color)),
            (None, None) => {}
        }
    }

    fn translate(&self, calls: &mut Vec<Expr>) {
        let x = self.part(Group::Translate, "x");
        let y = self.part(Group::Translate, "y");
        match (x, y) {
            (Some(x), Some(y)) => calls.push(Expr {
                code: format!("translate({}, {})", x.code, y.code),
                lazy: x.lazy || y.lazy,
            }),
            (Some(x), None) => calls.push(wrapped("translate_x", x)),
            (None, Some(y)) => calls.push(wrapped("translate_y", y)),
            (None, None) => {}
        }
    }

    /// A state that writes only some of the three keeps the others from below.
    fn transition(&self, above: &[&Self], calls: &mut Vec<Expr>) {
        let moves = self.part(Group::Transition, "moves");
        let duration = self.part(Group::Transition, "duration");
        let curve = self.part(Group::Transition, "curve");
        let is_first = above
            .iter()
            .all(|scope| scope.part(Group::Transition, "moves").is_none());
        let is_complete = duration.is_some() && curve.is_some();
        if let Some(moves) = moves.filter(|_| is_first || is_complete) {
            let default_duration = Expr::now("150");
            let default_curve = Expr::now("Curve::Default");
            let duration = duration.unwrap_or(&default_duration);
            let curve = curve.unwrap_or(&default_curve);
            calls.push(Expr {
                code: format!(
                    "transition({}, {}, {})",
                    moves.code, duration.code, curve.code
                ),
                lazy: duration.lazy,
            });
            return;
        }
        let singles = [
            ("transition_moves", moves),
            ("transition_duration", duration),
            ("transition_curve", curve),
        ];
        for (method, value) in singles {
            if let Some(value) = value {
                calls.push(wrapped(method, value));
            }
        }
    }

    /// A line height written on its own wins over the one that comes with a text size.
    fn text(&self, above: &[&Self], calls: &mut Vec<Expr>) {
        if let Some(size) = self.part(Group::Text, "size") {
            calls.push(size.clone());
        }
        if let Some(leading) = self.part(Group::Text, "leading") {
            calls.push(wrapped("line_height", leading));
            return;
        }
        let is_set_above = above
            .iter()
            .any(|scope| scope.part(Group::Text, "leading").is_some());
        let implied = self.part(Group::Text, "implied");
        if let Some(implied) = implied.filter(|_| !is_set_above) {
            calls.push(wrapped("line_height", implied));
        }
    }

    fn inherited<'a>(&'a self, above: &[&'a Self], group: Group, key: &str) -> Option<&'a Expr> {
        let own = self.part(group, key);
        own.or_else(|| above.iter().rev().find_map(|scope| scope.part(group, key)))
    }

    fn shadow(&self, above: &[&Self], calls: &mut Vec<Expr>) {
        let name = self.inherited(above, Group::Shadow, "name");
        let color = self.inherited(above, Group::Shadow, "color");
        match (name, color) {
            (Some(name), Some(color)) => calls.extend(tinted_shadow(&name.code, color)),
            (Some(name), None) => calls.push(Expr::now(format!("shadow_{}()", name.code))),
            (None, _) => {}
        }
    }

    fn gradient(&self, above: &[&Self], calls: &mut Vec<Expr>) {
        let read = |key| self.inherited(above, Group::Gradient, key);
        let Some(angle) = read("angle") else {
            return;
        };
        let clear = Expr::now("transparent_black()");
        let place = |key, default: f32| {
            let written = read(key).and_then(|place| place.code.parse().ok());
            written.unwrap_or(default)
        };
        let mut stops = vec![(
            read("from").unwrap_or(&clear).clone(),
            place("from_at", 0.0),
        )];
        if let Some(via) = read("via") {
            stops.push((via.clone(), place("via_at", 0.5)));
        }
        stops.push((read("to").unwrap_or(&clear).clone(), place("to_at", 1.0)));
        let stops = stop_list(stops);
        calls.push(Expr {
            code: format!("gradient({}, &[{}])", angle.code, stops.code),
            lazy: stops.lazy,
        });
    }

    /// Space between children: a gap where the element lays them out, margins otherwise.
    fn space(&self, above: &[&Self], calls: &mut Vec<Expr>) {
        let has_layout =
            self.has_slot("display") || above.iter().any(|scope| scope.has_slot("display"));
        if let Some(gap) = self.part(Group::Space, "gap_y") {
            if !has_layout {
                calls.push(Expr::now("flex()"));
                calls.push(Expr::now("flex_col()"));
            }
            calls.push(gap.clone());
        }
        let gap_x = self.part(Group::Space, "gap_x");
        if let Some(gap) = gap_x.filter(|_| has_layout) {
            calls.push(gap.clone());
        }
        let margin_x = self.part(Group::Space, "margin_x");
        let margin_x = margin_x.filter(|_| gap_x.is_none() || !has_layout);
        for margin in [margin_x, self.part(Group::Space, "margin_y")] {
            let Some(margin) = margin else {
                continue;
            };
            let inner = joined(std::slice::from_ref(margin));
            calls.push(Expr::now(format!(
                "children_look(|look| look.not_first(|look| look{inner}))"
            )));
        }
    }

    fn divide(&self, calls: &mut Vec<Expr>) {
        let mut inner = Vec::new();
        if let Some(width) = self.part(Group::Divide, "x") {
            inner.push(wrapped("border_r", width));
        }
        if let Some(width) = self.part(Group::Divide, "y") {
            inner.push(wrapped("border_b", width));
        }
        if let Some(color) = self.part(Group::Divide, "color") {
            inner.push(wrapped("border_color", color));
        }
        let inner = joined(&inner);
        calls.push(Expr::now(format!(
            "children_look(|look| look.not_last(|look| look{inner}))"
        )));
    }
}

pub fn wrapped(method: &str, value: &Expr) -> Expr {
    Expr {
        code: format!("{method}({})", value.code),
        lazy: value.lazy,
    }
}

/// `.a().b()`, with the calls that read `vars` gathered in one `.using(..)`.
fn joined(calls: &[Expr]) -> String {
    let mut code = String::new();
    let mut index = 0;
    while index < calls.len() {
        let is_lazy = calls[index].lazy;
        let run = calls[index..]
            .iter()
            .take_while(|call| call.lazy == is_lazy)
            .count();
        let chain: String = calls[index..index + run]
            .iter()
            .map(|call| format!(".{}", call.code))
            .collect();
        if is_lazy {
            let reads_vars = chain.contains("vars.");
            let name = if reads_vars { "vars" } else { "_" };
            code.push_str(&format!(".using(|look, {name}| look{chain})"));
        } else {
            code.push_str(&chain);
        }
        index += run;
    }
    code
}

/// `scale(0.97)`.
pub fn number_call(method: &str, value: f32) -> Expr {
    Expr::now(format!("{method}({})", float(value)))
}
