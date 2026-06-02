use std::fmt::Write;

use crate::scanner::TreeNode;
use serde::Serialize;

#[derive(Serialize)]
struct JsonEntry {
    _tool: String,
    name: String,
    #[serde(rename = "type")]
    entry_type: String,
    size: u64,
    children: Vec<JsonEntry>,
}

fn to_json_entry(node: &TreeNode) -> JsonEntry {
    JsonEntry {
        _tool: "dirstat".to_string(),
        name: node.name.clone(),
        entry_type: if node.is_dir {
            "directory".into()
        } else {
            "file".into()
        },
        size: node.size,
        children: node.children.iter().map(to_json_entry).collect(),
    }
}

/// 输出纯文本树
pub fn format_tree(node: &TreeNode, prefix: &str, _is_last: bool) -> String {
    let mut out = String::new();

    if prefix.is_empty() {
        out.push_str(&node.name);
        out.push_str("/\n");
    }

    let child_count = node.children.len();
    for (i, child) in node.children.iter().enumerate() {
        let last = i == child_count - 1;

        // 绘制连接线
        if !prefix.is_empty() {
            out.push_str(prefix);
        }
        if last {
            out.push_str("└── ");
        } else {
            out.push_str("├── ");
        }

        if child.is_dir {
            out.push_str(&child.name);
            out.push_str("/\n");

            // 计算子节点的前缀
            let child_prefix = if prefix.is_empty() {
                if last {
                    String::from("    ")
                } else {
                    String::from("│   ")
                }
            } else {
                let base = if last { "    " } else { "│   " };
                format!("{}{}", prefix, base)
            };

            // recursive call has non-empty prefix, no header to skip
            out.push_str(&format_tree(child, &child_prefix, last));
        } else {
            out.push_str(&child.name);
            if child.size > 0 {
                out.push_str(&format!(" ({} bytes)", child.size));
            }
            out.push('\n');
        }
    }

    out
}

/// 输出 JSON
pub fn format_json(node: &TreeNode) -> String {
    let entry = to_json_entry(node);
    serde_json::to_string_pretty(&entry).unwrap_or_else(|_| "{}".to_string())
}

/// 输出 Mermaid 流程图
pub fn format_mermaid(node: &TreeNode) -> String {
    let mut out = String::from("graph TD\n");
    let root_id = sanitize_id(&node.name);
    out.push_str(&format!("    {}[\"{}\"]\n", root_id, node.name));
    mermaid_walk(node, &root_id, &mut out);
    out
}

fn mermaid_walk(node: &TreeNode, parent_id: &str, out: &mut String) {
    for child in &node.children {
        let child_id = format!("{}_{}", parent_id, sanitize_id(&child.name));
        let label = if child.is_dir {
            format!("{}📁", &child.name)
        } else {
            child.name.clone()
        };
        out.push_str(&format!("    {}[\"{}\"]\n", child_id, label));
        out.push_str(&format!("    {} --> {}\n", parent_id, child_id));
        if child.is_dir {
            mermaid_walk(child, &child_id, out);
        }
    }
}

/// 输出平坦路径列表 (TSV 格式)
/// 每行: path	type	size
pub fn format_paths(node: &TreeNode) -> String {
    let mut out = String::new();
    // 根目录本身
    let _ = writeln!(out, "{}	{}	{}", node.name, if node.is_dir { "directory" } else { "file" }, node.size);
    paths_walk(node, &node.name, &mut out);
    out
}

fn paths_walk(node: &TreeNode, parent_path: &str, out: &mut String) {
    for child in &node.children {
        let full_path = if parent_path == "/" || parent_path.is_empty() {
            child.name.clone()
        } else {
            format!("{}/{}", parent_path, child.name)
        };
        let entry_type = if child.is_dir { "directory" } else { "file" };
        let _ = writeln!(out, "{}	{}	{}", full_path, entry_type, child.size);
        if child.is_dir {
            paths_walk(child, &full_path, out);
        }
    }
}

fn sanitize_id(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '_' || c == '-' {
            c
        } else {
            '_'
        })
        .collect()
}
