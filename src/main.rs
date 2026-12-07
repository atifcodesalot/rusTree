
use std::print;
use std::println;

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::string::String;

const TAB: &str = "    ";
const FILLED_TAB: &str = "│    ";

struct FileNode {
    name: String,
    children: Option<Vec<FileNode>>,
    is_leaf: bool,
}

fn get_filename(path: &PathBuf) -> String {
    let fn_ = path.file_name();

    match fn_ {
        Some(fn_) => return String::from(fn_.to_str().unwrap()),
        None => return String::from(path.to_str().unwrap()),
    };
}

fn get_nodes(root_dir: &PathBuf) -> Result<FileNode, std::io::Error> {
    if root_dir.is_file() {
        let filenode = FileNode {
            name: get_filename(root_dir),
            children: None,
            is_leaf: true,
        };
        return Ok(filenode);
    }
    let mut subtree = FileNode {
        name: get_filename(root_dir),
        children: Some(vec![]),
        is_leaf: false,
    };
    let mut childvec: Vec<FileNode> = vec![];

    for ent in fs::read_dir(root_dir)? {
        let f = ent?.path();
        if f.is_dir() {
            let inner = get_nodes(&f)?;
            childvec.push(inner);
        } else {
            let leaf = FileNode {
                name: get_filename(&f),
                children: None,
                is_leaf: true,
            };
            childvec.push(leaf);
        }
    }
    subtree.children = Some(childvec);
    Ok(subtree)
}

fn print_node(node: &FileNode, tail: &String) {
    print!("{}└───", tail);
    println!("{}", node.name)
}

fn print_tree(root: &FileNode, tail: &String, last: bool) {
    print_node(root, tail);
    let inner_tail = if last {
        tail.clone() + TAB
    } else {
        tail.clone() + FILLED_TAB
    };
    if let Some(children) = &root.children {
        for child in children {
            if child.is_leaf {
                print_node(child, &inner_tail);
            } else {
                let is_last: bool = children.last().unwrap().name == child.name;
                print_tree(child, &inner_tail, is_last);
            }
        }
    }
}

fn get_root(args: &Vec<String>) -> Option<&Path> {
    let root = args.get(1)?;
    return Some(Path::new(root));
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let root_dir = get_root(&args);

    match root_dir {
        Some(root_dir) => {
            let filetree = get_nodes(&PathBuf::from(root_dir));
            match filetree {
                Err(e) => println!("Failed: {}!", e),

                Ok(filetree) => print_tree(&filetree, &String::from(""), true),
            }
        }
        None => println!("Supply a path."),
    }
}
