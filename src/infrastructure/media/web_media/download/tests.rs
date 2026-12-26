use super::*;

#[test]
fn runtime_list_keeps_both_paths_and_resets_defaults_only_once() {
    let mut command = Command::new("yt-dlp");
    javascript_args(
        &mut command,
        &["dir/deno.exe".into(), "Program Files/node.exe".into()],
    );
    assert_eq!(
        command.get_args().collect::<Vec<_>>(),
        [
            "--no-js-runtimes",
            "--js-runtimes",
            "deno:dir/deno.exe",
            "--js-runtimes",
            "node:Program Files/node.exe"
        ]
    );
}

#[test]
fn final_error_precedes_runtime_warnings_and_trailing_advice() {
    let warning = "WARNING: [youtube] No supported JavaScript runtime could be found.";
    let message = failure_summary(&format!(
        "{warning}\r\nERROR: first attempt\r\nERROR: [youtube] Video unavailable\r\nWARNING: retry later\r\n"
    ));
    assert!(message.starts_with("[youtube] Video unavailable"));
    assert!(message.contains("Node.js 22+"));
    assert!(failure_summary(warning).contains("Settings > Dependencies"));
}

#[test]
fn other_failures_keep_their_own_diagnostic() {
    assert_eq!(
        failure_summary("WARNING: Retrying\nERROR: Failed to resolve host"),
        "Failed to resolve host"
    );
    assert_eq!(failure_summary("ffmpeg\nInvalid input\n"), "Invalid input");
    assert!(!failure_summary("").is_empty());
}
