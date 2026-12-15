use sigmaos_logsave::*;
use std::path::{Path, PathBuf};

#[test]
fn typescript_path_appends() {
    assert_eq!(
        typescript_path(std::path::Path::new("/tmp/x.log")),
        PathBuf::from("/tmp/x.log.typescript")
    );
}

#[test]
fn header_has_timestamp() {
    let h = typescript_header(1_700_000_000);
    assert!(h.contains("Script started on"));
    assert!(h.contains("2023-11-14"));
}

#[test]
fn run_logged_writes_both_files() {
    let dir = std::env::temp_dir().join(format!("logsave{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("out.log");
    let code = run_logged(
        &LogsaveOptions::default(),
        &log,
        &["echo".to_string(), "hello".to_string()],
    )
    .unwrap();
    assert_eq!(code, 0);
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "hello\n");
    let ts = std::fs::read_to_string(typescript_path(&log)).unwrap();
    assert!(ts.contains("Script started on"));
    assert!(ts.contains("hello"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn append_mode() {
    let dir = std::env::temp_dir().join(format!("logsavea{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("a.log");
    let opts = LogsaveOptions {
        append: true,
        verbose: false,
    };
    run_logged(&opts, &log, &["echo".into(), "one".into()]).unwrap();
    run_logged(&opts, &log, &["echo".into(), "two".into()]).unwrap();
    let content = std::fs::read_to_string(&log).unwrap();
    assert!(content.contains("one"));
    assert!(content.contains("two"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn propagates_exit_code() {
    let dir = std::env::temp_dir().join(format!("logsaver{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("r.log");
    let code = run_logged(
        &LogsaveOptions::default(),
        &log,
        &["sh".into(), "-c".into(), "exit 3".into()],
    )
    .unwrap();
    assert_eq!(code, 3);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn empty_command_errors() {
    let r = run_logged(&LogsaveOptions::default(), Path::new("/tmp/x"), &[]);
    assert!(matches!(r, Err(ComponentError::Usage(_))));
}
