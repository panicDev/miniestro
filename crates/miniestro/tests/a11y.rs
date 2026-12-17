//! What `assertAccessible` reports: the screen's controls a name cannot reach.

use miniestro::a11y::{find, find_rules, Rule};
use miniestro::screen::{Element, Rect, ScreenTree, CLICKABLE, ENABLED, LONG_CLICKABLE, VISIBLE};

fn node(depth: u16, text: &str, b: [i32; 4]) -> Element {
    Element {
        depth,
        text: text.into(),
        bounds: Rect {
            left: b[0],
            top: b[1],
            right: b[2],
            bottom: b[3],
        },
        flags: VISIBLE | ENABLED,
        ..Default::default()
    }
}

fn button(mut e: Element) -> Element {
    e.flags |= CLICKABLE;
    e
}

fn screen(nodes: Vec<Element>) -> ScreenTree {
    ScreenTree::new(nodes, 1080, 2400)
}

#[test]
fn a_clickable_with_no_name_is_reported() {
    let icon = button(Element {
        desc: String::new(),
        ..node(0, "", [10, 10, 110, 110])
    });
    let s = screen(vec![icon, button(node(0, "Continue", [10, 200, 300, 260]))]);
    assert_eq!(
        find(&s),
        vec![miniestro::a11y::Finding {
            element: 0,
            rule: Rule::UnlabeledClickable
        }]
    );
}

#[test]
fn a_clickable_container_named_by_a_child_is_not_reported() {
    // A card that takes the tap and draws its own title: a screen reader reads the title.
    let card = button(node(0, "", [0, 0, 500, 300]));
    let title = node(1, "Order #12", [16, 16, 400, 60]);
    let s = screen(vec![card, title]);
    assert!(find(&s).is_empty());
}

#[test]
fn a_child_in_another_window_does_not_name_its_parent() {
    let card = button(node(0, "", [0, 0, 500, 300]));
    let mut other = node(1, "Keyboard key", [16, 16, 60, 60]);
    other.window = 1;
    let s = screen(vec![card, other]);
    assert_eq!(find(&s).len(), 1, "the card is still unnamed");
}

#[test]
fn an_icon_with_a_description_is_named() {
    let mut icon = button(node(0, "", [10, 10, 110, 110]));
    icon.desc = "Close".into();
    assert!(find(&screen(vec![icon])).is_empty());
}

#[test]
fn a_long_clickable_counts_as_a_control_too() {
    let mut row = node(0, "", [10, 10, 500, 110]);
    row.flags |= LONG_CLICKABLE;
    assert_eq!(find(&screen(vec![row])).len(), 1);
}

#[test]
fn two_controls_with_one_name_are_reported() {
    let a = button(node(0, "Delete", [10, 10, 110, 110]));
    let b = button(node(0, "delete", [10, 200, 110, 300]));
    let s = screen(vec![a, b]);
    assert_eq!(
        find_rules(&s, &[Rule::DuplicateLabel]),
        vec![
            miniestro::a11y::Finding {
                element: 0,
                rule: Rule::DuplicateLabel
            },
            miniestro::a11y::Finding {
                element: 1,
                rule: Rule::DuplicateLabel
            },
        ]
    );
}

#[test]
fn a_control_inside_another_with_the_same_name_is_not_a_duplicate() {
    let outer = button(node(0, "Play", [0, 0, 300, 300]));
    let mut inner = button(node(1, "Play", [10, 10, 100, 100]));
    inner.parent = Some(0);
    let s = screen(vec![outer, inner]);
    assert!(find_rules(&s, &[Rule::DuplicateLabel]).is_empty());
}

#[test]
fn only_the_rules_asked_for_are_looked_for() {
    let icon = button(node(0, "", [10, 10, 110, 110]));
    let a = button(node(0, "Delete", [10, 200, 110, 300]));
    let b = button(node(0, "Delete", [10, 400, 110, 500]));
    let s = screen(vec![icon, a, b]);
    assert_eq!(find_rules(&s, &[]).len(), 0, "no rule, no finding");
    assert_eq!(find_rules(&s, &[Rule::UnlabeledClickable]).len(), 1);
    assert_eq!(find_rules(&s, &[Rule::DuplicateLabel]).len(), 2);
}

#[test]
fn rules_are_named_as_a_flow_writes_them() {
    assert_eq!(
        Rule::parse("unlabeledClickable"),
        Some(Rule::UnlabeledClickable)
    );
    assert_eq!(Rule::parse("DuplicateLabel"), Some(Rule::DuplicateLabel));
    assert_eq!(Rule::parse("smallTarget"), None);
    assert_eq!(
        Rule::ALL.map(Rule::name),
        ["unlabeledClickable", "duplicateLabel"]
    );
}
