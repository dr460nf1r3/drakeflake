use super::*;

#[test]
fn copies_are_writable() {
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("image.iso");
    std::fs::write(&image, "image").unwrap();
    std::fs::set_permissions(&image, std::os::unix::fs::PermissionsExt::from_mode(0o444)).unwrap();
    let copy = dir.path().join("copy.iso");

    copy_image(&image, &copy).unwrap();
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), "image");
    assert!(!std::fs::metadata(&copy).unwrap().permissions().readonly());
    let refused = copy_image(Path::new("/nonexistent/image.iso"), &copy).unwrap_err();
    assert_eq!(refused.destination, copy);
}

#[cfg(target_os = "linux")]
#[test]
fn a_failed_copy_keeps_the_older_image() {
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("copy.iso");
    std::fs::write(&copy, "older").unwrap();

    // Opens as a regular file and fails at the first read, as a broken disk does.
    copy_image(Path::new("/proc/self/mem"), &copy).unwrap_err();

    assert_eq!(std::fs::read_to_string(&copy).unwrap(), "older");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_copy_replaces_the_image_a_link_names_and_a_leftover_part() {
    let dir = tempfile::tempdir().unwrap();
    let [image, kept, link, part] = [
        "image.iso",
        "kept.iso",
        "link.iso",
        ".kept.iso.drakeflake-part",
    ]
    .map(|name| dir.path().join(name));

    std::fs::write(&image, "new").unwrap();
    std::fs::write(&kept, "older").unwrap();
    std::fs::write(&part, "ne").unwrap();
    std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o444)).unwrap();
    std::os::unix::fs::symlink(&kept, &link).unwrap();

    copy_image(&image, &link).unwrap();

    assert!(link.is_symlink() && !part.exists());
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), "new");
}
