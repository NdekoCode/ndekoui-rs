use ndekoui_gpui::prelude::*;

use super::data::{ARTICLES, Article};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Helpful,
    Unclear,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reader {
    index: usize,
    pub query: String,
    read: Vec<&'static str>,
    verdicts: Vec<(&'static str, Verdict)>,
    pub spoken: String,
}

impl Reader {
    pub fn new() -> Self {
        Self {
            index: 1,
            query: String::new(),
            read: vec!["unbox"],
            verdicts: Vec::new(),
            spoken: String::new(),
        }
    }

    pub fn article(&self) -> &'static Article {
        &ARTICLES[self.index]
    }

    pub fn open(&mut self, id: &str) {
        let mut articles = ARTICLES.iter();
        if let Some(index) = articles.position(|article| article.id == id) {
            self.index = index;
        }
    }

    pub fn articles_in(&self, section: &str) -> Vec<&'static Article> {
        let wanted = self.query.trim().to_lowercase();
        let articles = ARTICLES.iter();
        let shown = articles.filter(|article| {
            let is_here = article.section == section;
            is_here && says(article, &wanted)
        });
        shown.collect()
    }

    pub fn has_no_match(&self) -> bool {
        let wanted = self.query.trim().to_lowercase();
        !ARTICLES.iter().any(|article| says(article, &wanted))
    }

    pub fn previous(&self) -> Option<&'static Article> {
        let index = self.index.checked_sub(1)?;
        ARTICLES.get(index)
    }

    pub fn next(&self) -> Option<&'static Article> {
        ARTICLES.get(self.index + 1)
    }

    pub fn is_read(&self, id: &str) -> bool {
        self.read.contains(&id)
    }

    pub fn toggle_read(&mut self) {
        let id = self.article().id;
        if self.is_read(id) {
            self.read.retain(|read| *read != id);
            self.spoken = "Marked as not read".to_string();
            return;
        }
        self.read.push(id);
        self.spoken = "Marked as read".to_string();
    }

    pub fn progress_text(&self) -> String {
        format!("{} of {} read", self.read.len(), ARTICLES.len())
    }

    pub fn progress_style(&self) -> Look {
        let share = self.read.len() as f64 / ARTICLES.len() as f64;
        Look::new().scale_x(share as f32)
    }

    pub fn verdict(&self) -> Option<Verdict> {
        let id = self.article().id;
        let mut verdicts = self.verdicts.iter();
        let found = verdicts.find(|(article, _)| *article == id);
        found.map(|(_, verdict)| *verdict)
    }

    pub fn judge(&mut self, verdict: Verdict) {
        let id = self.article().id;
        self.verdicts.retain(|(article, _)| *article != id);
        self.verdicts.push((id, verdict));
        self.spoken = thanks_of(verdict).to_string();
    }
}

fn says(article: &Article, wanted: &str) -> bool {
    let title = article.title.to_lowercase();
    let lead = article.lead.to_lowercase();
    title.contains(wanted) || lead.contains(wanted)
}

pub fn thanks_of(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Helpful => "Thank you, noted",
        Verdict::Unclear => "Thank you, we will rewrite this page",
    }
}

pub fn read_label_of(is_read: bool) -> &'static str {
    if is_read {
        return "Read";
    }
    "Mark as read"
}

pub fn anchor_of(id: &str) -> String {
    format!("#{id}")
}
