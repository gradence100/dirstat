use std::fs;

#[test]
fn debug_scanner() {
    let dir = std::env::temp_dir().join("dirstat_dbg2");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("keep.txt"), "keep").unwrap();
    fs::write(dir.join("ignore.txt"), "ignore").unwrap();
    fs::write(dir.join(".gitignore"), "ignore.txt\n").unwrap();

    let tree = dirstat::scanner::scan(&dir).unwrap();
    eprintln!("root: {} (dir={})", tree.name, tree.is_dir);
    for child in &tree.children {
        eprintln!("  child: {} (dir={}, size={})", child.name, child.is_dir, child.size);
    }
    let names: Vec<&str> = tree.children.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"keep.txt"), "keep.txt should be present, got {:?}", names);
    assert!(!names.contains(&"ignore.txt"), "ignore.txt should be filtered, got {:?}", names);

    let _ = fs::remove_dir_all(&dir);
}
