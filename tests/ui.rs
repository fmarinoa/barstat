use barstat::ui::{
    figure,
    menu::{clip, top},
    status::pad,
};

const FS: &str = "\u{2007}"; // FIGURE SPACE

#[test]
fn figure_rounds_and_pads_with_figure_space() {
    assert_eq!(figure(5.4, 3), format!("{FS}{FS}5"));
    assert_eq!(figure(9.5, 2), "10");
    assert_eq!(figure(123.0, 2), "123"); // overflows, never truncates
}

#[test]
fn pad_is_two_digits_or_dashes() {
    assert_eq!(pad(Some(7.6)), format!("{FS}8"));
    assert_eq!(pad(None), "--");
}

#[test]
fn top_sorts_desc_caps_and_drops_idle() {
    let items = [
        (1.0, "a"),
        (30.0, "b"),
        (0.4, "idle"),
        (4.0, "d"),
        (2.0, "c"),
    ];
    let items = items.map(|(v, n)| (v, n.to_owned())).to_vec();
    let row = |n: &str, v: &str| (n.to_owned(), v.to_owned());
    assert_eq!(
        top(items, 3, "%", 0),
        [row("b", "30%"), row("d", "4%"), row("c", "2%")]
    );
}

#[test]
fn top_of_nothing_is_empty() {
    assert!(top(vec![], 5, " MB", 0).is_empty());
    assert!(top(vec![(0.2, "x".into())], 5, "%", 0).is_empty());
}

#[test]
fn top_keeps_decimals_and_drops_what_rounds_to_zero() {
    let items = vec![
        (4.54, "a".into()),
        (0.04, "idle".into()),
        (0.06, "b".into()),
    ];
    let row = |n: &str, v: &str| (n.to_owned(), v.to_owned());
    assert_eq!(top(items, 5, "%", 1), [row("a", "4.5%"), row("b", "0.1%")]);
}

#[test]
fn clip_cuts_long_names_with_ellipsis() {
    assert_eq!(clip("WhatsApp", 8), "WhatsApp");
    assert_eq!(clip("Google Chrome Helper", 8), "Google …");
    assert_eq!(clip("añoñoño", 3), "añ…"); // chars, not bytes
}
