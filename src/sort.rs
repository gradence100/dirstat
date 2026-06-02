use crate::scanner::TreeNode;

/// Recursively compute total size for each directory node.
/// Returns the total size (sum of all children).
pub fn compute_dir_sizes(node: &mut TreeNode) -> u64 {
    if !node.is_dir {
        return node.size;
    }
    let mut total = 0u64;
    for child in node.children.iter_mut() {
        total += compute_dir_sizes(child);
    }
    node.size = total;
    total
}

/// Recursively sort children of each node by size (largest first).
/// Directories and files are sorted together by size descending.
pub fn sort_tree(node: &mut TreeNode) {
    node.children.sort_by(|a, b| {
        b.size.cmp(&a.size)
    });
    for child in node.children.iter_mut() {
        if child.is_dir {
            sort_tree(child);
        }
    }
}
