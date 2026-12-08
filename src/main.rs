use befli::{Core, ErrorsTypes, Value, path::Path};

use crate::core::WatchFN;
mod core;

fn main() {
    let mut fl = befli::new();

    let ls = fl.add("ls").set_bio("Print a list of files").key();

    let copy = fl
        .add("copy")
        .set_bio("Copy file to a new path")
        .set_value(2)
        .key();

    let slice = fl
        .add("slice")
        .set_bio("Print a slice of file text")
        .set_value(1)
        .key();

    let mv = fl
        .add("move")
        .set_bio("Move a file to a new path")
        .set_value(2)
        .key();

    let read = fl.add("read").set_bio("Read file/files").key();

    let del = fl.add("del").set_bio("Delete files/symlinks/dirs").key();

    let mkdir = fl.add("mkdir").set_bio("Create dir/dirs").key();

    let mkfile = fl.add("mkfile").set_bio("Create file/files").key();

    let lines = fl
        .add("lines")
        .set_bio("Print file content with line numbers")
        .key();

    let write = fl.add("write").set_bio("Overwrite file").set_value(1).key();

    let find = fl
        .add("find")
        .set_bio("Find text in the file")
        .set_value(1)
        .key();

    let count = fl
        .add("count")
        .set_bio("Count occurrences of text in a file")
        .set_value(1)
        .key();

    let mask = fl
        .add("mask")
        .set_bio("Mask text in file")
        .set_value(1)
        .key();

    let len = fl.add("len").set_bio("Print length of file text").key();

    let len_lines = fl
        .add("len-lines")
        .set_bio("Print number of lines in a file")
        .key();

    let reverse = fl
        .add("reverse")
        .set_bio("Print reversed text of file")
        .key();

    let reverse_lines = fl
        .add("reverse-lines")
        .set_bio("Print reversed lines of file")
        .key();

    let watch = fl
        .add("watch")
        .set_bio("Watch file changes: <mode> <file>\n  -n: bell notification\n  -r: read\n  -rl: lines\n  -l: len\n  -ll: len-lines\n  -rv: reverse\n  -rvl: reverse-lines")
        .set_value(2)
        .key();

    if fl.get_status(&ls) {
        core::ls(&mut fl.search_subpath(&ls));
    }

    if fl.get_status(&del) {
        core::del(&fl.search_subpath(&del));
    }

    if fl.get_status(&read) {
        core::read(&fl.search_subpath(&read));
    }

    if fl.get_status(&mkdir) {
        core::mkdir(&fl.search_subarg(&mkdir));
    }

    if fl.get_status(&mkfile) {
        core::mkfile(&fl.search_subarg(&mkfile));
    }

    if fl.get_status(&lines) {
        core::lines(&fl.search_subpath(&lines));
    }

    if fl.get_status(&reverse) {
        core::reverse(&fl.search_subpath(&reverse));
    }

    if fl.get_status(&reverse_lines) {
        core::reverse_lines(&fl.search_subpath(&reverse_lines));
    }

    match fl.parse(&write) {
        Ok(v) => core::write(&v[0]),
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    match fl.parse(&slice) {
        Ok(v) => core::slice(&v[0], &fl.search_subpath(&slice)),
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    match fl.parse(&watch) {
        Ok(v) => {
            let cmd = match v[0].as_str() {
                "-n" => WatchFN::Note,
                "-r" => WatchFN::Read,
                "-rl" => WatchFN::Lines,
                "-l" => WatchFN::Len,
                "-ll" => WatchFN::LenLines,
                "-rv" => WatchFN::Reverse,
                "-rvl" => WatchFN::ReverseLines,
                _ => return,
            };

            core::watch(&v[1], &cmd);
        }
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    match fl.parse(&mask) {
        Ok(v) => core::mask(&v[0], &fl.search_subpath(&mask)),
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    match fl.parse(&find) {
        Ok(v) => {
            core::find(&v[0], &fl.search_subpath(&find));
        }
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    match fl.parse(&mv) {
        Ok(v) => {
            core::mv(&v);
        }
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    match fl.parse(&copy) {
        Ok(v) => {
            core::copy(&v);
        }
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    match fl.parse(&count) {
        Ok(v) => {
            core::count(&v[0], &fl.search_subpath(&count));
        }
        Err(e) => match e.types {
            ErrorsTypes::None => {}
            _ => println!("{}", e.value),
        },
    }

    if fl.get_status(&len) {
        core::len(&fl.search_subpath(&len));
    }

    if fl.get_status(&len_lines) {
        core::lenline(&fl.search_subpath(&len_lines));
    }

    fl.gen_help(befli::Colors::Red);
}
