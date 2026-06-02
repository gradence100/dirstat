use std::fs;
use std::path::Path;

/// 创建一个临时目录结构用于测试
fn setup_test_dir(base: &Path) {
    fs::create_dir_all(base.join("src")).unwrap();
    fs::create_dir_all(base.join("docs")).unwrap();
    fs::write(base.join("README.md"), "# Test").unwrap();
    fs::write(base.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(base.join("docs/guide.md"), "# Guide").unwrap();

    // 创建 .gitignore 忽略 docs 目录
    fs::write(base.join(".gitignore"), "docs/\n").unwrap();
}

/// 创建带不同大小文件的目录结构用于排序测试
fn setup_sort_test_dir(base: &Path) {
    fs::create_dir_all(base.join("sub")).unwrap();
    fs::write(base.join("small.txt"), "a").unwrap();
    // medium: 100 bytes
    fs::write(base.join("medium.dat"), &[b'x'; 100]).unwrap();
    // large: 1000 bytes
    fs::write(base.join("large.dat"), &[b'y'; 1000]).unwrap();
    // sub dir: small + big = 505 bytes
    fs::write(base.join("sub/tiny.txt"), "hello").unwrap();
    fs::write(base.join("sub/big.dat"), &[b'z'; 500]).unwrap();
}

#[test]
fn test_scan_basic() {
    let dir = std::env::temp_dir().join("dirstat_test_basic");
    let _ = fs::remove_dir_all(&dir);
    setup_test_dir(&dir);

    // 用 dirstat 扫描
    let tree = dirstat::scanner::scan(&dir).unwrap();

    assert!(tree.is_dir);
    assert_eq!(tree.name, "dirstat_test_basic");

    // 应该包含 README.md 和 src/，但不包含 docs/（被 .gitignore 过滤）
    let names: Vec<&str> = tree.children.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"README.md"), "should include README.md");
    assert!(names.contains(&"src"), "should include src/");
    assert!(!names.contains(&"docs"), "docs/ should be gitignored");

    // 验证 src 子目录
    if let Some(src) = tree.children.iter().find(|c| c.name == "src") {
        assert!(src.is_dir);
        assert_eq!(src.children.len(), 1);
        assert_eq!(src.children[0].name, "main.rs");
    } else {
        panic!("src/ not found");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_scan_empty_dir() {
    let dir = std::env::temp_dir().join("dirstat_test_empty");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let tree = dirstat::scanner::scan(&dir).unwrap();
    assert!(tree.is_dir);
    assert!(tree.children.is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_scan_gitignore() {
    let dir = std::env::temp_dir().join("dirstat_test_gitignore");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    fs::write(dir.join("keep.txt"), "keep").unwrap();
    fs::write(dir.join("ignore.txt"), "ignore").unwrap();
    fs::write(dir.join(".gitignore"), "ignore.txt\n").unwrap();

    let tree = dirstat::scanner::scan(&dir).unwrap();
    let names: Vec<&str> = tree.children.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"keep.txt"), "keep.txt should be present");
    assert!(!names.contains(&"ignore.txt"), "ignore.txt should be filtered");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_sort_by_size() {
    let dir = std::env::temp_dir().join("dirstat_test_sort");
    let _ = fs::remove_dir_all(&dir);
    setup_sort_test_dir(&dir);

    let mut tree = dirstat::scanner::scan(&dir).unwrap();

    // Compute sizes and sort
    dirstat::compute_dir_sizes(&mut tree);
    dirstat::sort_tree(&mut tree);

    // The root should have children sorted by size descending:
    // large.dat (1000) > sub/ (505) > medium.dat (100) > small.txt (1)
    let names: Vec<&str> = tree.children.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["large.dat", "sub", "medium.dat", "small.txt"],
        "children should be sorted by size descending");

    // Check sizes were computed correctly
    assert_eq!(tree.children[0].size, 1000, "large.dat should be 1000 bytes");
    // sub/ should be 500 + 5 = 505 bytes
    assert_eq!(tree.children[1].size, 505, "sub/ should be 505 bytes total");

    // Within sub/, children should also be sorted
    let sub = &tree.children[1];
    let sub_names: Vec<&str> = sub.children.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(sub_names, vec!["big.dat", "tiny.txt"],
        "sub children should be sorted by size descending");

    let _ = fs::remove_dir_all(&dir);
}
