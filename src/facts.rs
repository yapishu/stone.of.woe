use heapless::{String, Vec};

const FACTS_TEXT: &str = include_str!("../facts.txt");
const DEFAULT_FACT: &str = "The fact file is empty.";
const MAX_LINE_CHARS: usize = 96;
const MAX_LINES: usize = 14;
const REGULAR_CHARS_PER_LINE: usize = 20;
const SMALL_CHARS_PER_LINE: usize = 28;
const REGULAR_MAX_LINES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactFont {
    Regular,
    Small,
}

pub type FactLine = String<MAX_LINE_CHARS>;

#[derive(Clone, Debug)]
pub struct WrappedFact {
    pub font: FactFont,
    pub lines: Vec<FactLine, MAX_LINES>,
}

pub struct Facts {
    total: usize,
}

impl Facts {
    pub fn new() -> Self {
        let total = FACTS_TEXT
            .lines()
            .filter(|line| !line.trim().is_empty())
            .count();
        Self { total }
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn wrapped(&self, index: usize) -> WrappedFact {
        let text = self.get(index);
        let regular = wrap_lines(text, REGULAR_CHARS_PER_LINE);
        if regular.len() <= REGULAR_MAX_LINES {
            WrappedFact {
                font: FactFont::Regular,
                lines: regular,
            }
        } else {
            WrappedFact {
                font: FactFont::Small,
                lines: wrap_lines(text, SMALL_CHARS_PER_LINE),
            }
        }
    }

    fn get(&self, index: usize) -> &'static str {
        if self.total == 0 {
            return DEFAULT_FACT;
        }

        FACTS_TEXT
            .lines()
            .filter(|line| !line.trim().is_empty())
            .nth(index % self.total)
            .unwrap_or(DEFAULT_FACT)
    }
}

fn wrap_lines(text: &str, max_chars: usize) -> Vec<FactLine, MAX_LINES> {
    let mut lines = Vec::<FactLine, MAX_LINES>::new();
    let mut current = FactLine::new();

    for word in text.split_whitespace() {
        let current_len = current.chars().count();
        let word_len = word.chars().count();
        let needed = current_len + word_len + usize::from(!current.is_empty());

        if needed > max_chars && !current.is_empty() {
            let _ = lines.push(current.clone());
            current.clear();
        }

        if !current.is_empty() {
            let _ = current.push(' ');
        }
        let _ = current.push_str(word);
    }

    if !current.is_empty() {
        let _ = lines.push(current);
    }

    if lines.is_empty() {
        let mut fallback = FactLine::new();
        let _ = fallback.push_str(DEFAULT_FACT);
        let _ = lines.push(fallback);
    }

    lines
}
