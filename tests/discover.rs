use rustonic_scanner::discover::discover;
use rustonic_scanner::Format;
use std::fs;
use std::path::{Path, PathBuf};

/// Creates the library of a VST3 bundle at the place the current platform expects it.
fn make_bundle_binary(bundle: &Path, stem: &str) -> PathBuf {
    #[cfg(target_os = "windows")]
    let (dir, file) = (
        bundle.join("Contents").join("x86_64-win"),
        format!("{stem}.vst3"),
    );
    #[cfg(target_os = "macos")]
    let (dir, file) = (bundle.join("Contents").join("MacOS"), stem.to_string());
    #[cfg(all(unix, not(target_os = "macos")))]
    let (dir, file) = (
        bundle
            .join("Contents")
            .join(format!("{}-linux", std::env::consts::ARCH)),
        format!("{stem}.so"),
    );

    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file);
    fs::write(&path, b"x").unwrap();
    path
}

#[test]
fn finds_bundles_and_files_and_ignores_everything_else() {
    let root = tempfile::tempdir().unwrap();
    let vendor = root.path().join("Vendor");
    fs::create_dir_all(&vendor).unwrap();

    let bundle = vendor.join("Example EQ.vst3");
    let bundle_binary = make_bundle_binary(&bundle, "Example EQ");
    fs::write(vendor.join("Synth.clap"), b"x").unwrap();

    fs::write(vendor.join("readme.txt"), b"x").unwrap();
    fs::write(vendor.join("Old Plugin.dll"), b"x").unwrap(); // VST2 is not supported
    fs::create_dir_all(vendor.join("Broken.vst3")).unwrap(); // a bundle with no library

    let found = discover(&[root.path().to_path_buf()]);

    assert_eq!(found.len(), 2, "found: {found:?}");
    assert_eq!(found[0].format, Format::Vst3);
    assert_eq!(found[0].path, bundle);
    assert_eq!(found[0].binary, bundle_binary);
    assert_eq!(found[1].format, Format::Clap);
    assert_eq!(found[1].binary, found[1].path);
}

#[test]
fn missing_folders_are_skipped() {
    let found = discover(&[PathBuf::from("/this/folder/does/not/exist")]);
    assert!(found.is_empty());
}
