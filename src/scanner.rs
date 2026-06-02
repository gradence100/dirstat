use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// 树节点：代表一个文件或目录
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub children: Vec<TreeNode>,
}

/// 递归扫描目录，用 ignore::Walk 实现 .gitignore 感知
pub fn scan(root: &Path) -> Result<TreeNode, Box<dyn std::error::Error>> {
    let root_name = root
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| {
            root.canonicalize()
                .ok()
                .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
                .unwrap_or_else(|| "root".to_string())
        });

    let walk = ignore::WalkBuilder::new(root)
        .git_ignore(true).parents(false).hidden(false).require_git(false)
        .build();

    let mut all_paths: Vec<PathBuf> = Vec::new();
    for result in walk {
        match result {
            Ok(entry) => {
                let path = entry.path().to_path_buf();
                if path != root {
                    all_paths.push(path);
                }
            }
            Err(_) => continue,
        }
    }

    all_paths.sort_by(|a, b| a.to_string_lossy().cmp(&b.to_string_lossy()));
    let children = build_tree(root, &all_paths);
    Ok(TreeNode {
        name: root_name,
        is_dir: true,
        size: 0,
        children,
    })
}

/// 按路径组件分组递归构建树
fn build_tree(root: &Path, paths: &[PathBuf]) -> Vec<TreeNode> {
    let mut groups: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();

    for p in paths {
        let rel = match p.strip_prefix(root) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let mut comps = rel.components();
        let first = match comps.next() {
            Some(c) => c.as_os_str().to_string_lossy().to_string(),
            None => continue,
        };

        // 剩余的路径组件
        let rest: PathBuf = comps.collect();
        groups.entry(first.clone()).or_default().push(
            if rest.as_os_str().is_empty() {
                // 直接子项，保留原始路径用于 stat
                p.to_path_buf()
            } else {
                // 子树中的项：重新构造相对于 root 的完整路径
                let mut full = root.to_path_buf();
                full.push(&first);
                full.push(&rest);
                full
            },
        );
    }

    let mut result: Vec<TreeNode> = Vec::new();

    for (name, sub_paths) in groups {
        let first_sub = &sub_paths[0];
        let meta = std::fs::metadata(first_sub).ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);

        if is_dir {
            let children = build_tree(&root.join(&name), &sub_paths);
            result.push(TreeNode {
                name,
                is_dir: true,
                size: 0,
                children,
            });
        } else {
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            result.push(TreeNode {
                name,
                is_dir: false,
                size,
                children: vec![],
            });
        }
    }

    result
}
