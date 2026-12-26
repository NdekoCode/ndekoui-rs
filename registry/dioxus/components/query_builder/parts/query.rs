#![allow(dead_code, reason = "an item uses only some of the helpers")]

use super::fields::{CUSTOMERS, Customer, Field, Rule};

pub const ROOT: usize = 0;

const DEEPEST: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Group { takes_any: bool },
    Rule(Rule),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: usize,
    pub parent: Option<usize>,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    nodes: Vec<Node>,
    next_id: usize,
}

impl Query {
    pub fn new() -> Self {
        let root = Node {
            id: ROOT,
            parent: None,
            kind: Kind::Group { takes_any: false },
        };
        Self {
            nodes: vec![root],
            next_id: 1,
        }
    }

    pub fn of(rules: Vec<Rule>) -> Self {
        let mut query = Self::new();
        for rule in rules {
            query.add_rule(ROOT, rule);
        }
        query
    }

    fn add(&mut self, parent: usize, kind: Kind) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.nodes.push(Node {
            id,
            parent: Some(parent),
            kind,
        });
        id
    }

    pub fn add_rule(&mut self, parent: usize, rule: Rule) {
        self.add(parent, Kind::Rule(rule));
    }

    pub fn add_group(&mut self, parent: usize, takes_any: bool) -> usize {
        self.add(parent, Kind::Group { takes_any })
    }

    fn node(&self, id: usize) -> Option<&Node> {
        self.nodes.iter().find(|node| node.id == id)
    }

    pub fn children_of(&self, id: usize) -> Vec<usize> {
        let children = self.nodes.iter().filter(|node| node.parent == Some(id));
        children.map(|node| node.id).collect()
    }

    pub fn place_of(&self, id: usize) -> usize {
        let parent = self.node(id).and_then(|node| node.parent);
        let siblings = parent.map(|parent| self.children_of(parent));
        let place = siblings.and_then(|ids| ids.iter().position(|sibling| *sibling == id));
        place.unwrap_or(0)
    }

    pub fn parent_of(&self, id: usize) -> usize {
        let parent = self.node(id).and_then(|node| node.parent);
        parent.unwrap_or(ROOT)
    }

    fn depth_of(&self, id: usize) -> usize {
        let parent = self.node(id).and_then(|node| node.parent);
        match parent {
            Some(parent) => 1 + self.depth_of(parent),
            None => 0,
        }
    }

    pub fn can_nest(&self, id: usize) -> bool {
        self.depth_of(id) < DEEPEST
    }

    pub fn is_group(&self, id: usize) -> bool {
        let node = self.node(id);
        node.is_some_and(|node| matches!(node.kind, Kind::Group { .. }))
    }

    pub fn takes_any(&self, id: usize) -> bool {
        let node = self.node(id);
        node.is_some_and(|node| node.kind == Kind::Group { takes_any: true })
    }

    pub fn set_takes_any(&mut self, id: usize, next: bool) {
        let mut nodes = self.nodes.iter_mut();
        if let Some(node) = nodes.find(|node| node.id == id) {
            node.kind = Kind::Group { takes_any: next };
        }
    }

    pub fn rule(&self, id: usize) -> Rule {
        match self.node(id).map(|node| &node.kind) {
            Some(Kind::Rule(rule)) => rule.clone(),
            _ => Rule::new(Field::Town),
        }
    }

    pub fn edit_rule(&mut self, id: usize, edit: impl FnOnce(&mut Rule)) {
        let mut nodes = self.nodes.iter_mut();
        let found = nodes.find(|node| node.id == id);
        if let Some(Kind::Rule(rule)) = found.map(|node| &mut node.kind) {
            edit(rule);
        }
    }

    pub fn remove(&mut self, id: usize) {
        for child in self.children_of(id) {
            self.remove(child);
        }
        self.nodes.retain(|node| node.id != id);
    }

    pub fn clear(&mut self) {
        for child in self.children_of(ROOT) {
            self.remove(child);
        }
    }

    pub fn joiner_of(&self, id: usize) -> &'static str {
        if self.place_of(id) == 0 {
            return "Where";
        }
        if self.takes_any(self.parent_of(id)) {
            return "or";
        }
        "and"
    }

    fn accepts_at(&self, id: usize, customer: &Customer) -> bool {
        let Some(node) = self.node(id) else {
            return true;
        };
        let takes_any = match &node.kind {
            Kind::Rule(rule) => return rule.accepts(customer),
            Kind::Group { takes_any } => *takes_any,
        };
        let children = self.children_of(id);
        if children.is_empty() {
            return true;
        }
        let mut answers = children
            .iter()
            .map(|child| self.accepts_at(*child, customer));
        if takes_any {
            return answers.any(|answer| answer);
        }
        answers.all(|answer| answer)
    }

    pub fn matching(&self) -> Vec<Customer> {
        let customers = CUSTOMERS.into_iter();
        customers
            .filter(|customer| self.accepts_at(ROOT, customer))
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.children_of(ROOT).is_empty()
    }

    pub fn is_ready(&self) -> bool {
        self.nodes.iter().all(|node| match &node.kind {
            Kind::Rule(rule) => rule.is_ready(),
            Kind::Group { .. } => true,
        })
    }

    fn text_at(&self, id: usize) -> String {
        let Some(node) = self.node(id) else {
            return String::new();
        };
        if let Kind::Rule(rule) = &node.kind {
            return rule.text();
        }
        let children = self.children_of(id);
        let texts: Vec<String> = children.iter().map(|child| self.text_at(*child)).collect();
        let mut joiner = " and ";
        if self.takes_any(id) {
            joiner = " or ";
        }
        let text = texts.join(joiner);
        let needs_marks = id != ROOT && texts.len() > 1;
        if needs_marks {
            return format!("({text})");
        }
        text
    }

    pub fn text(&self) -> String {
        if self.is_empty() {
            return "Every customer".to_string();
        }
        self.text_at(ROOT)
    }
}
