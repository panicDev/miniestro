//! What `assertAccessible` reports: the controls on a screen that a name cannot reach, so a
//! screen reader announces "button" and an agent's `tapOn` matches nothing.

use crate::screen::{ScreenTree, CLICKABLE, LONG_CLICKABLE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// A control with no text, description or hint, and nothing under it that has one.
    UnlabeledClickable,
    /// Two controls a screen reader (and a selector) cannot tell apart by name.
    DuplicateLabel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    pub element: usize,
    pub rule: Rule,
}

impl Rule {
    pub const ALL: [Rule; 2] = [Rule::UnlabeledClickable, Rule::DuplicateLabel];

    /// The name a flow writes it by.
    pub fn name(self) -> &'static str {
        match self {
            Rule::UnlabeledClickable => "unlabeledClickable",
            Rule::DuplicateLabel => "duplicateLabel",
        }
    }

    /// The rule `s` names, ignoring case.
    pub fn parse(s: &str) -> Option<Rule> {
        Rule::ALL
            .into_iter()
            .find(|r| r.name().eq_ignore_ascii_case(s))
    }
}

/// Everything `Rule::ALL` reports.
pub fn find(tree: &ScreenTree) -> Vec<Finding> {
    find_rules(tree, &Rule::ALL)
}

/// What `rules` report, in screen order.
pub fn find_rules(tree: &ScreenTree, rules: &[Rule]) -> Vec<Finding> {
    let controls: Vec<usize> = (0..tree.elements.len())
        .filter(|&i| {
            let e = &tree.elements[i];
            tree.matchable(i) && (e.clickable() || e.has(LONG_CLICKABLE))
        })
        .collect();
    let mut found: Vec<Finding> = Vec::new();
    if rules.contains(&Rule::UnlabeledClickable) {
        for &i in &controls {
            if name(tree, i).is_empty() {
                found.push(Finding {
                    element: i,
                    rule: Rule::UnlabeledClickable,
                });
            }
        }
    }
    if rules.contains(&Rule::DuplicateLabel) {
        for &i in &controls {
            let mine = name(tree, i).to_lowercase();
            if mine.is_empty() {
                continue;
            }
            let twin = controls.iter().any(|&j| {
                j != i
                    && name(tree, j).to_lowercase() == mine
                    && !tree.is_ancestor(i, j)
                    && !tree.is_ancestor(j, i)
            });
            if twin {
                found.push(Finding {
                    element: i,
                    rule: Rule::DuplicateLabel,
                });
            }
        }
    }
    found.sort_by_key(|f| f.element);
    found
}

/// The name a screen reader reads for the element: its own label, else the first one drawn
/// inside it (a card that takes the tap and draws its title).
fn name(tree: &ScreenTree, i: usize) -> &str {
    let e = &tree.elements[i];
    if !e.label().is_empty() {
        return e.label();
    }
    for d in tree.elements.iter().skip(i + 1) {
        if d.depth <= e.depth || d.window != e.window {
            break;
        }
        if !d.label().is_empty() {
            return d.label();
        }
    }
    ""
}
