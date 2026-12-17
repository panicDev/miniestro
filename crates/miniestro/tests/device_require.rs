//! The switch that makes a run without the hardware it needs fail instead of skip.

#[path = "common/hardware.rs"]
mod hardware;

/// One test in its own binary, so it owns the process's environment.
#[test]
fn a_run_that_needs_the_hardware_panics_rather_than_skipping() {
    let clear = || unsafe {
        std::env::remove_var("MINIESTRO_REQUIRE_DEVICE");
        std::env::remove_var("MINIESTRO_DEVICE");
        std::env::remove_var("MINIESTRO_WEB");
    };
    clear();
    assert_eq!(hardware::serial(), None);
    assert!(!hardware::web());

    unsafe { std::env::set_var("MINIESTRO_DEVICE", "emulator-5554") };
    assert_eq!(hardware::serial().as_deref(), Some("emulator-5554"));
    assert_eq!(
        hardware::or_panic(None::<&str>, false, "MINIESTRO_DEVICE"),
        None
    );

    unsafe { std::env::set_var("MINIESTRO_REQUIRE_DEVICE", "1") };
    assert_eq!(hardware::serial().as_deref(), Some("emulator-5554"));
    let why = std::panic::catch_unwind(hardware::web).unwrap_err();
    assert_eq!(
        why.downcast_ref::<String>().map(String::as_str),
        Some("MINIESTRO_REQUIRE_DEVICE is set, but MINIESTRO_WEB is not")
    );
}
