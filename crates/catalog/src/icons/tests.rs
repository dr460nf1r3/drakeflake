use flate2::Compression;
use flate2::write::GzEncoder;
use tar::{Builder, EntryType, Header};

use super::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

fn archive(entries: &[(&str, EntryType, &[u8])]) -> Vec<u8> {
    let mut builder = Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));

    for &(name, kind, bytes) in entries {
        let mut header = Header::new_gnu();

        // `set_path` refuses the names an attacker would use.
        header.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
        header.set_entry_type(kind);
        header.set_size(u64::try_from(bytes.len()).unwrap());
        header.set_mode(0o755);

        if kind == EntryType::Symlink {
            header.set_link_name("/etc/passwd").unwrap();
        }

        header.set_cksum();
        builder.append(&header, bytes).unwrap();
    }

    builder.into_inner().unwrap().finish().unwrap()
}

#[test]
fn a_theme_icon_is_a_plain_name() {
    let longest = "a".repeat(MAX_THEME_NAME);

    for name in [
        "kate",
        "org.kde.kate",
        "cc.cubocore.CoreAction",
        "0ad",
        "notepad++",
        "a_b-c",
        &longest,
    ] {
        assert!(is_theme_icon_name(name), "{name}");
    }

    let too_long = format!("{longest}a");

    for name in [
        "",
        "file:///etc/passwd",
        "/etc/passwd",
        "../x",
        ".hidden",
        "a/b",
        r"a\b",
        "http://host/x.png",
        "image://x/y",
        "data:image",
        "two words",
        "kate\n",
        "käte",
        &too_long,
    ] {
        assert!(!is_theme_icon_name(name), "{name}");
    }
}

#[test]
fn only_plain_png_files_leave_the_archive() {
    let huge = [PNG, &vec![0; 300 * 1024]].concat();

    let packed = archive(&[
        ("./good.png", EntryType::Regular, PNG),
        ("kdePackages.kate_org.kde.kate.png", EntryType::Regular, PNG),
        ("../up.png", EntryType::Regular, PNG),
        ("/abs.png", EntryType::Regular, PNG),
        ("sub/below.png", EntryType::Regular, PNG),
        (".hidden.png", EntryType::Regular, PNG),
        ("script.sh", EntryType::Regular, PNG),
        ("link.png", EntryType::Symlink, &[]),
        ("svg.png", EntryType::Regular, b"<svg/>"),
        ("huge.png", EntryType::Regular, &huge),
    ]);

    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("icons");
    std::fs::create_dir_all(&dir).unwrap();

    assert_eq!(unpack(packed.as_slice(), &dir).unwrap(), 2);

    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();

    names.sort();
    assert_eq!(names, ["good.png", "kdePackages.kate_org.kde.kate.png"]);
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn a_cut_archive_is_an_error() {
    let packed = archive(&[("good.png", EntryType::Regular, PNG)]);
    let dir = tempfile::tempdir().unwrap();

    unpack(&packed[..packed.len() / 2], dir.path()).unwrap_err();
}
