//! What a package holds, in which order, and what it refuses.

use flate2::read::GzDecoder;
use kidou_package::{MANIFEST, MAX_ENTRIES, MAX_UNPACKED, WASM, fit, pack};
use tar::Archive;

/// Empty files of the paths `paths`.
fn empty(paths: &[&str]) -> Vec<(String, Vec<u8>)> {
    let file = |path: &&str| ((*path).to_owned(), Vec::new());
    paths.iter().map(file).collect()
}

#[test]
fn files_go_by_name_at_each_level_each_folder_once_before_what_it_holds() {
    // As whole paths, `a-b.slint` sorts before `a/x.slint`; as names, `a` sorts before `a-b`.
    let files = empty(&[
        "layout/a-b.slint",
        "layout/a/x/deep.slint",
        "layout/a/b.slint",
    ]);
    let package = pack(Vec::new(), files).expect("a package");
    let mut archive = Archive::new(GzDecoder::new(&package[..]));
    let paths: Vec<String> = (archive.entries().expect("a tar"))
        .map(|entry| {
            let entry = entry.expect("an entry");
            assert_eq!(entry.header().mtime().expect("a time"), 0);
            entry.path().expect("a path").display().to_string()
        })
        .collect();
    let expected = [
        MANIFEST,
        "layout",
        "layout/a",
        "layout/a/b.slint",
        "layout/a/x",
        "layout/a/x/deep.slint",
        "layout/a-b.slint",
    ];
    assert_eq!(paths, expected);
}

#[test]
fn what_kidou_does_not_unpack_is_refused() {
    let names = [
        ("plugin.wasm", true),
        ("Mark-2_b.svg", true),
        ("com10", true),
        ("console", true),
        ("", false),
        (".hidden", false),
        ("..", false),
        ("a b", false),
        (r"a\b", false),
        ("C:", false),
        ("mönd.svg", false),
        ("nul", false),
        ("Aux.svg", false),
        ("LPT0.tar.gz", false),
        ("com9", false),
    ];
    for (name, fits) in names {
        assert_eq!(fit(name), fits, "{name:?}");
    }
    // Beside the manifest and `layout`, one file more than fits.
    let many: Vec<String> = (0..MAX_ENTRIES - 1)
        .map(|at| format!("layout/{at}"))
        .collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let large = usize::try_from(MAX_UNPACKED).expect("a usize") + 1;
    for (files, why) in [
        (empty(&["layout/art/nul.svg"]), "\"nul.svg\" is no name"),
        (empty(&["layout//mark.svg"]), "\"\" is no name"),
        (
            empty(&["layout/Mark.svg", "layout/mark.svg"]),
            "a second file",
        ),
        (
            empty(&["layout/a/x.svg", "layout/A/y.svg"]),
            "a second file",
        ),
        (empty(&["Plugin.toml"]), "a second file"),
        (empty(&many), "at most 256 files and folders"),
        (vec![(WASM.to_owned(), vec![0; large])], "bytes together"),
    ] {
        let refused = pack(Vec::new(), files).expect_err(why);
        assert!(refused.contains(why), "{refused}");
    }
    assert!(pack(Vec::new(), empty(&many[1..])).is_ok());
}
