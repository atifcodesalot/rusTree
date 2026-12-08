
use std::fs::DirEntry;
use std::print;
use std::println;

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::string::String;

const TAB: &str = "    ";
const FILLED_TAB: &str = "│    ";


fn get_fn_from_path(path: &PathBuf) -> String {
    let fn_ = path.file_name();

    match fn_ {
        Some(fn_) => return String::from(fn_.to_str().unwrap()),
        None => return String::from(path.to_str().unwrap()),
    };
}


fn get_fn_from_direntry(ent: &DirEntry) -> String {
    let binding = ent.file_name();
    let fn_ = binding.to_str();
    match fn_ {
        Some(fn_) => return String::from(fn_),
        None => return String::from("?"),
    };
}

fn print_nodes(root_dir: &PathBuf, tail: &String, last: bool) -> Result<u8, std::io::Error> {
    print_node(&&get_fn_from_path(root_dir), tail);

    let inner_tail = if last {
        tail.clone() + TAB
    } 
    else {
        tail.clone() + FILLED_TAB
    };

    let children = fs::read_dir(root_dir)?
                                .collect::<Result<Vec<_>, std::io::Error>>()?;
    if children.is_empty() {
        return Ok(0);
    }

    let last_fn = get_fn_from_direntry(&children.last().unwrap());

    for ent in  children{
        let f = ent.path();
        let curfn = get_fn_from_direntry(&ent);
        let is_last: bool = last_fn == curfn;
        if f.is_dir() {
            print_nodes(&f, &inner_tail, is_last)?;
        } else {
            print_node(&curfn, &inner_tail);
        }
    }
    Ok(0)
}

fn print_node(name: &String, tail: &String) {
    println!("{}└───{}", tail, name);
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
            let stat = print_nodes(
                &root_dir.to_path_buf(), &String::from(""), true);
            match stat {
                Err(e) => println!("Error: {}", e),
                Ok(_) => {}
            }
        }
        None => println!("Supply a path."),
    }
}
