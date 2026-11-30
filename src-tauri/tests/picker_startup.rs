use std::fs;

/// D-225: spawns the real `wayfinder-native` executable with `DISPLAY`
/// and `WAYLAND_DISPLAY` removed, so any attempt to reach GTK or a
/// display would surface as its own distinct failure. A malformed
/// `--request` file and a trailing `--request` with no value must
/// both exit 1 -- `fail_closed_on_invalid_request`'s own exit code --
/// with no GTK/GStreamer/display text on stderr, proving the refusal
/// happens in the precheck before `gst::init()`, not as a side effect
/// of having no display.
#[test]
fn fail_closed_on_invalid_request_refuses_a_real_pick_invocation_before_gtk_init() {
    let dir = std::env::temp_dir().join(format!("wf-invalid-request-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let bad = dir.join("bad.json");
    fs::write(&bad, "{ not json").unwrap();
    let bin = env!("CARGO_BIN_EXE_wayfinder-native");

    let malformed_output = std::process::Command::new(bin)
        .args(["--pick", "--request", bad.to_str().unwrap()])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .expect("spawn the real wayfinder-native binary");

    let trailing_output = std::process::Command::new(bin)
        .args(["--pick", "--request"])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .expect("spawn the real wayfinder-native binary");

    fs::remove_dir_all(&dir).unwrap();

    let stderr = String::from_utf8_lossy(&malformed_output.stderr).to_lowercase();
    assert_eq!(
        malformed_output.status.code(),
        Some(1),
        "a malformed --request file must be refused with exit 1 before any display/GTK attempt; stderr: {stderr}"
    );
    assert!(
        !stderr.contains("gtk") && !stderr.contains("gstreamer") && !stderr.contains("display") && !stderr.contains("x11"),
        "the refusal must come from the precheck, not a later display/GTK/gst failure: {stderr}"
    );
    assert_eq!(
        trailing_output.status.code(),
        Some(1),
        "a trailing --request with no value must be refused, not treated as if --request were absent"
    );
}
