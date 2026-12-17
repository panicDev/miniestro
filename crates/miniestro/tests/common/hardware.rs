//! The hardware a run was pointed at: a device, a browser.
//!
//! A run that set MINIESTRO_REQUIRE_DEVICE says it needs that hardware. One of those tests then
//! fails rather than skipping, so a run with a mistyped serial is not green with nothing tested.
//! Tests that the platform cannot run at all (Safari off macOS) still skip: no setting makes them
//! possible.

#![allow(dead_code)] // a test binary uses one of these, not all

/// This run needs the hardware it names.
fn required() -> bool {
    std::env::var("MINIESTRO_REQUIRE_DEVICE").is_ok()
}

/// `got`, or a panic when this run said it needs it.
pub fn or_panic<T>(got: Option<T>, required: bool, name: &str) -> Option<T> {
    if got.is_none() && required {
        panic!("MINIESTRO_REQUIRE_DEVICE is set, but {name} is not");
    }
    got
}

/// The Android device MINIESTRO_DEVICE names.
pub fn serial() -> Option<String> {
    or_panic(
        std::env::var("MINIESTRO_DEVICE").ok(),
        required(),
        "MINIESTRO_DEVICE",
    )
}

/// Whether this run drives a real browser (MINIESTRO_WEB=1).
pub fn web() -> bool {
    or_panic(
        std::env::var("MINIESTRO_WEB").ok(),
        required(),
        "MINIESTRO_WEB",
    )
    .is_some()
}
