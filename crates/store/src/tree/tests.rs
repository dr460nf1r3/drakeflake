use crate::tree_shape;

#[test]
fn tree_shape_lists_folders_and_options_depth_first() {
    let names = ["programs.vim", "services", "services.xserver.enable"];
    let shape = tree_shape(&names);
    let paths: Vec<&str> = shape.iter().map(|row| row.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "programs",
            "programs.vim",
            "services",
            "services.xserver",
            "services.xserver.enable"
        ]
    );

    let by_path = |path: &str| shape.iter().find(|row| row.path == path).unwrap();
    assert_eq!(by_path("services").depth, 0);
    assert!(by_path("services").is_option);
    assert!(by_path("services").has_children);
    assert_eq!(by_path("services").option_count, 2);
    assert!(!by_path("services.xserver").is_option);
    assert_eq!(by_path("services.xserver.enable").depth, 2);
    assert!(!by_path("services.xserver.enable").has_children);
}

#[test]
fn tree_shape_keeps_quoted_parts_whole() {
    let names = ["boot.kernel.sysctl.\"net.core.rmem_max\""];
    let shape = tree_shape(&names);
    let paths: Vec<&str> = shape.iter().map(|row| row.path.as_str()).collect();

    assert_eq!(
        paths,
        [
            "boot",
            "boot.kernel",
            "boot.kernel.sysctl",
            "boot.kernel.sysctl.\"net.core.rmem_max\""
        ]
    );

    let option = shape.last().unwrap();
    assert_eq!(option.label, "net.core.rmem_max");
    assert_eq!(option.depth, 3);
    assert!(option.is_option);
}

#[test]
fn tree_shape_keeps_children_under_their_parent() {
    let names = ["a-b.c", "a.x", "a.\"q.r\""];
    let shape = tree_shape(&names);
    let paths: Vec<&str> = shape.iter().map(|row| row.path.as_str()).collect();

    assert_eq!(paths, ["a", "a.\"q.r\"", "a.x", "a-b", "a-b.c"]);
}
