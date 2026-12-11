use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use regex::Regex;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
};

#[derive(Parser, Debug)]
#[command(version,about,long_about=None)]
struct Args {
    #[arg(long)]
    path: PathBuf,

    #[arg(long)]
    re: Regex,

    #[arg(short, long)]
    exclude: PathBuf,
}
fn main() -> Result<()> {
    let Args { path, re, exclude } = Args::parse();

    let result: Vec<String> = visit_path(path, exclude)?
        .iter()
        .map(|p| file_match(p, &re).unwrap())
        .flatten()
        .collect();
    result.iter().for_each(|s| println!("{}", s));
    Ok(())
}
fn file_match(path: &PathBuf, re: &Regex) -> Result<Vec<String>> {
    let file = File::open(path)?;
    let mut filepath = "unkonwn";
    if let Some(name) = path.to_str() {
        filepath = name
    }
    let mut result = vec![];
    let reader = BufReader::new(file);
    for (num, line) in reader.lines().enumerate() {
        let content = line?;
        if let Some(mat) = re.find(&content) {
            let replaced = re.replace(&content, mat.as_str().red().to_string());
            result.push(format!("{}:{}: {}", filepath, num, replaced));
        }
    }
    Ok(result)
}

fn visit_path<P>(path: P, exclude: P) -> Result<Vec<PathBuf>>
where
    P: AsRef<Path>,
{
    let mut result = vec![];
    visit_dir(path.as_ref(), exclude.as_ref(), &mut result)?;
    Ok(result)
}

fn visit_dir(dir: &Path, exclude: &Path, result: &mut Vec<PathBuf>) -> Result<()> {
    if dir == exclude {
        return Ok(());
    }
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let sub_path = entry.path();
            if entry.file_type()?.is_dir() {
                visit_dir(&sub_path, exclude, result)?;
            } else {
                result.push(sub_path)
            }
        }
    }
    Ok(())
}
