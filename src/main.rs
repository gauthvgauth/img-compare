use std::{process::exit, collections::btree_set::Difference};
use walkdir::{DirEntry, WalkDir};

use clap::Parser;
pub mod compare;

/// Simple program to detect duplicate images
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path of the directory to check duplicates in
    #[arg(short, long)]
    directory: Option<String>,

    /// Path of specific files to compare for duplication
    #[arg(short, long)]
    files: Option<Vec<String>>,

    /// Maximum number of files to parse
    #[arg(short, long, default_value_t = 100)]
    max: u8,

    /// Output path to put results in
    #[arg(short, long)]
    out: Option<String>,

    /// Recursively apply to folders in the directory
    #[arg(short, long, default_value_t=false)]
    recursive: bool,

    /// Ouput the number of files that would be compared, ignoring max
    #[arg(short, long, default_value_t=false)]
    count_only: bool
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name()
         .to_str()
         .map(|s| s.starts_with("."))
         .unwrap_or(false)
}

fn has_img_suffix(path: &str) -> bool {
    // TODO: add more file options
    let suffixes = Vec::from([".png", ".jpg", ".jpeg"]);
    return suffixes.into_iter().any(|suffix| path.ends_with(suffix));
}

fn is_img(entry: &DirEntry) -> bool {
    let path = entry.path().to_str().unwrap_or("");
    return has_img_suffix(&path);
}

fn prepare_files(directory: Option<String>, files: Option<Vec<String>>, recursive: bool) -> Vec<String> {
    let mut to_return: Vec<String> = Vec::new();
    let depth = if recursive { 2000 } else { 1 };
    if let Some(dir) = directory {
        let files = WalkDir::new(dir).max_depth(depth).into_iter()
                    .filter_entry(|e| !is_hidden(e))
                    .filter_map(|entry| entry.ok())
                    .filter(|entry| entry.metadata().is_ok() && entry.metadata().unwrap().is_file())
                    .filter(|entry| is_img(entry));
        for entry in files {
            to_return.push(entry.path().to_str().unwrap().to_string());
        }
    }
    if let Some(file_list) = files {
        for file in file_list {
            to_return.push(file);
        }
    }

    return to_return;
}

fn main() {
    let args = Args::parse();
    assert!(args.directory.is_some() || args.files.is_some(), "You need to specify a directory or files");
    let mut directory: Option<String> = args.directory;

    if directory.is_some() {
        let val = directory.unwrap();
        if val == "." {
            directory = Some(std::env::current_dir().unwrap().to_str().unwrap().to_owned());
        } else {
            directory = Some(val);
        }
    }


    let files_to_compare = prepare_files(directory, args.files, args.recursive);

    if args.count_only {
        println!("Would compare {} files in a run", files_to_compare.len());
        exit(0);
    }

    assert!(files_to_compare.len() >= 2, "Need at least two files to compare");
    let res = compare::Compare::do_compare(files_to_compare);
    println!("{}", res);
}