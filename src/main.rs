use std::env::args;
use std::fs;
use std::io;
use std::io::Error;
use std::result;

macro_rules! param_error {
    () => {
        Err(Error::new(
            io::ErrorKind::InvalidInput,
            "Error: invalid parameters",
        ))
    };
}

macro_rules! usage_error {
    () => {
        Err(Error::new(
            io::ErrorKind::InvalidInput,
            "Usage: rat <PARAMS> [FILE]",
        ))
    };
}

fn parse_args_to_array(mut args: Vec<String>) -> Result<Vec<String>, Error> {
    if args.len() <= 1 {
        return usage_error!();
    }
    // remove the first arg (program name)
    args.remove(0);
    return Ok(args);
}

fn get_files_from_input(parsed_input: &Vec<String>) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for token in parsed_input {
        match token.chars().next() {
            Some('-') => continue,
            Some(_) => files.push(token.to_string()),
            None => continue,
        }
    }
    return files;
}

fn get_args_from_input(parsed_input: &Vec<String>, file_names: &Vec<String>) -> Vec<String> {
    return parsed_input
        .into_iter()
        .filter(|token| !file_names.contains(token))
        .cloned()
        .collect();
}

/* We could implement a buffered reader for large files but that's not what rat is meant to be used for */
fn concatenate(file_names: &Vec<String>) -> Result<String, Error> {
    let concatenated_files: String = file_names
        .iter()
        .map(|file_name| fs::read_to_string(file_name))
        .collect::<Result<Vec<String>, _>>()?
        .join("");
    return Ok(concatenated_files);
}

fn add_line_numbers(lines: &mut Vec<String>) {
    *lines = lines
        .iter()
        .enumerate()
        .map(|(i, line)| (i + 1).to_string() + ": " + line)
        .collect();
}

fn add_line_ends(lines: &mut Vec<String>) {
    *lines = lines.iter().map(|line| line.to_owned() + "$").collect();
}

fn remove_empty_lines(lines: &mut Vec<String>) {
    *lines = lines
        .iter()
        .filter(|line| *line != "")
        .map(|line| line.to_owned())
        .collect();
}

fn apply_args(concatenated_files: &String, args: &Vec<String>) -> Result<String, Error> {
    let mut lines: Vec<String> = concatenated_files.lines().map(String::from).collect();
    for arg in args {
        // skip one because all arg String begin with '-'
        for char in arg.chars().skip(1) {
            match char {
                's' => remove_empty_lines(&mut lines),
                'n' => add_line_numbers(&mut lines),
                'E' => add_line_ends(&mut lines),
                _ => return param_error!(),
            }
        }
    }
    return Ok(lines.join("\n"));
}

fn main() -> result::Result<(), Error> {
    // get args from cmd and parse to array
    let parsed_input = parse_args_to_array(args().collect())?;

    // find files and arg tokens
    let file_names: Vec<String> = get_files_from_input(&parsed_input);

    // collect cmdline args for rat
    let args: Vec<String> = get_args_from_input(&parsed_input, &file_names);

    // concatenate contents
    let concatenated_files: String = concatenate(&file_names)?;

    // apply arg modifiers
    let final_string = apply_args(&concatenated_files, &args)?;

    // print
    println!("{final_string}");
    println!("{file_names:?}");
    println!("{args:?}");

    return Ok(());
}
