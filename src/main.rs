use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

use cesil::interpreter::Interpreter;
use cesil::lexemes::*;

fn main() {

    if let Some(file_name) = env::args().nth(1) {

        if let Ok(lines) = read_lines(file_name) {
            let mut interpreter = Interpreter::new();
            let mut is_data = false;

            lines.map_while(Result::ok).for_each(|l| {
                if !is_comment(&l) && !is_name(&l) {
                    if is_data_start(&l) {
                        is_data = true;
                    } else if is_data {
                        if let Ok(data) = parse_data(&l) {
                            _ =interpreter.add_data(&data);
                        }
                    } else {
                        if let Ok(instruction) = parse_line(&l) {
                            _ = interpreter.add_line(instruction)
                        }
                    }
                }
            });

            _ =interpreter.execute();
        }
    } else {
        eprintln!("Missing file.")
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
