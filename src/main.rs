use std::path::Path;
use std::env;

fn print_usage() {
    eprintln!("Usage: dirstat [OPTIONS] [DIRECTORY]");
    eprintln!();
    eprintln!("Options:");
    eprintln!("  -f, --format <tree|json|mermaid|paths>   Output format (default: tree)");
    eprintln!("  -s, --sort                           Sort by size (largest first)");
    eprintln!("  -h, --help                         Print this help");
    eprintln!();
    eprintln!("Scans a directory tree, respects .gitignore, and outputs the structure.");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut format = String::from("tree");
    let mut dir = String::from(".");
    let mut sort = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-f" | "--format" => {
                i += 1;
                if i < args.len() {
                    format = args[i].clone();
                } else {
                    eprintln!("Error: --format requires a value");
                    print_usage();
                    std::process::exit(1);
                }
            }
            "-s" | "--sort" => {
                sort = true;
            }
            "-h" | "--help" => {
                print_usage();
                return;
            }
            _ => {
                dir = args[i].clone();
            }
        }
        i += 1;
    }

    let path = Path::new(&dir);
    if !path.exists() {
        eprintln!("Error: directory '{}' does not exist", dir);
        std::process::exit(1);
    }
    if !path.is_dir() {
        eprintln!("Error: '{}' is not a directory", dir);
        std::process::exit(1);
    }

    let mut tree = match dirstat::scanner::scan(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Error scanning directory: {}", e);
            std::process::exit(1);
        }
    };

    if sort {
        dirstat::compute_dir_sizes(&mut tree);
        dirstat::sort_tree(&mut tree);
    }

    match format.as_str() {
        "json" => println!("{}", dirstat::fmt::format_json(&tree)),
        "mermaid" => println!("{}", dirstat::fmt::format_mermaid(&tree)),
        "paths" => print!("{}", dirstat::fmt::format_paths(&tree)),
        "tree" | _ => print!("{}", dirstat::fmt::format_tree(&tree, "", true)),
    }
}
