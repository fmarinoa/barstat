use barstat::sources::processes::{gpu_pct, parse_creator};

#[test]
fn parse_creator_splits_pid_and_name() {
    assert_eq!(
        parse_creator("pid 414, WindowServer"),
        (Some(414), "WindowServer")
    );
    assert_eq!(parse_creator("pid 1, a, b"), (Some(1), "a, b"));
}

#[test]
fn parse_creator_never_panics_on_odd_shapes() {
    assert_eq!(parse_creator("pid"), (None, "pid")); // `who[4..]` used to panic here
    assert_eq!(parse_creator(""), (None, ""));
    assert_eq!(parse_creator("kernel_task"), (None, "kernel_task"));
    assert_eq!(parse_creator("pid x, Name"), (None, "Name"));
}

#[test]
fn gpu_pct_is_delta_over_elapsed() {
    assert_eq!(gpu_pct(Some(1_000), 501_000, 1e6), 50.0);
}

#[test]
fn gpu_pct_is_zero_for_new_or_closed_clients() {
    assert_eq!(gpu_pct(None, 5_000, 1e9), 0.0);
    assert_eq!(gpu_pct(Some(9_000), 5_000, 1e9), 0.0);
}
