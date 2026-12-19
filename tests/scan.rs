use rustonic_scanner::scan::{scan, ScanOptions};
use rustonic_scanner::Status;
use std::path::PathBuf;
use std::time::Duration;

#[test]
fn a_file_that_is_not_a_library_is_reported_and_does_not_stop_the_scan() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("Fake.clap"), b"this is not a library").unwrap();

    let options = ScanOptions {
        dirs: vec![dir.path().to_path_buf()],
        timeout: Duration::from_secs(30),
        previous: None,
        scanner_exe: PathBuf::from(env!("CARGO_BIN_EXE_rustonic-scanner")),
    };
    let db = scan(&options, |_, _| {});

    assert_eq!(db.plugins.len(), 1);
    assert_eq!(db.plugins[0].name, "Fake");
    assert_eq!(db.plugins[0].status, Status::LoadFailed);
}
