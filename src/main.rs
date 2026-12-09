use std::env::args;
use std::fmt::Write;
use std::fs::read_to_string;
use std::io::Error;
use std::io::ErrorKind;
use std::result;

type Op = fn(&mut Vec<String>);
const OPS: [(char, Op); 3] = [
    ('s', remove_empty_lines),
    ('n', add_line_numbers),
    ('E', add_line_ends),
];

fn input_error(message: &str) -> Error {
    return Error::new(ErrorKind::InvalidInput, message);
}

fn parse_args_to_array(mut args: Vec<String>) -> Result<Vec<String>, Error> {
    if args.len() <= 1 {
        return Err(input_error("Usage: rat <PARAMS> [FILE]"));
    }
    // remove the first arg (program name)
    args.remove(0);
    return Ok(args);
}

/* We could implement a buffered reader for large files but that's not what rat is meant to be used for */
fn concatenate(file_names: &Vec<String>) -> Result<String, Error> {
    return Ok(file_names
        .iter()
        .map(|file_name| read_to_string(file_name))
        .collect::<Result<Vec<String>, _>>()?
        .join(""));
}

// no additional mem usage
fn add_line_numbers(lines: &mut Vec<String>) {
    let mut line_num = String::new();
    lines
        .iter_mut() // iterates through &mut T
        .enumerate()
        .for_each(|(i, line)| {
            line_num.clear();
            write!(line_num, "{}: ", i + 1).unwrap();
            line.insert_str(0, &line_num);
        });
}

fn add_line_ends(lines: &mut Vec<String>) {
    lines.iter_mut().for_each(|line| line.push('$'));
}

fn remove_empty_lines(lines: &mut Vec<String>) {
    lines.retain(|line| !line.is_empty());
}

fn apply_args(concatenated_files: String, args: Vec<String>) -> Result<String, Error> {
    let mut lines: Vec<String> = concatenated_files.lines().map(String::from).collect();
    let flags: Vec<char> = args
        .iter()
        .flat_map(|arg| arg.strip_prefix('-'))
        .flat_map(|arg| arg.chars())
        .collect();
    OPS.iter()
        .filter(|(key, _)| flags.contains(key))
        .for_each(|(_, op)| op(&mut lines));
    return Ok(lines.join("\n"));
}

// all args begin with a '-', everything else must be a file
fn get_files_and_args(parsed_input: Vec<String>) -> (Vec<String>, Vec<String>) {
    return parsed_input
        .into_iter()
        .partition(|token| token.chars().next().unwrap() != '-');
}

fn main() -> result::Result<(), Error> {
    // get args from cmd and parse to array
    let parsed_input = parse_args_to_array(args().collect())?;

    // find files and arg tokens
    let (file_names, args) = get_files_and_args(parsed_input);

    // concatenate contents
    let concatenated_files = concatenate(&file_names)?;

    // apply arg modifiers
    let final_string = apply_args(concatenated_files, args)?;

    // print()
    println!("{final_string}");

    return Ok(());
}
