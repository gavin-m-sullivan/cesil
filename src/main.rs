use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Lines};
use std::path::Path;

use cesil::interpreter::{CesilInterpreterError, Interpreter};
use cesil::lexemes::*;

fn main() {
    if let Some(file_name) = env::args().nth(1) {
        if let Ok(lines) = read_lines(file_name) {
            let mut interpreter = Interpreter::new();
            let mut is_data = false;

            match build_lines_and_data(lines, &mut interpreter, &mut is_data) {
                Ok(()) => (),
                Err(error) => {
                    match error {
                        CesilInterpreterError::BadData => eprintln!("Malformed data."),
                        CesilInterpreterError::BadInstruction => eprintln!("Unknow instruction."),
                        _ => eprintln!("Error occurred"),
                    }

                    return;
                }
            }
            eprintln!("About to execute");
            match interpreter.execute() {
                Ok(()) => println!("Program completed."),
                Err(CesilInterpreterError::NoInstructions) => eprintln!("No instructions."),
                Err(CesilInterpreterError::NoSuchLabel) => eprintln!("Label not defined."),
                Err(CesilInterpreterError::NoSuchStore) => eprintln!("Store not defined."),
                _ => (),
            }
        }
    } else {
        eprintln!("Missing file.")
    }
}

fn build_lines_and_data(
    lines: Lines<BufReader<File>>,
    interpreter: &mut Interpreter,
    is_data: &mut bool,
) -> Result<(), CesilInterpreterError> {
    for line in lines.map_while(Result::ok).into_iter() {
        if !is_comment(&line) && !is_name(&line) && !is_data_end(&line) {
            if is_data_start(&line) {
                *is_data = true;
            } else if *is_data {
                if let Ok(data) = parse_data(&line) {
                    if let Err(error) = interpreter.add_data(&data) {
                        return Err(error);
                    }
                } else {
                    return Err(CesilInterpreterError::BadData);
                }
            } else {
                if let Ok(instruction) = parse_line(&line) {
                    if let Err(error) = interpreter.add_line(instruction) {
                        return Err(error);
                    }
                } else {
                    return Err(CesilInterpreterError::BadInstruction);
                }
            }
        }
    }

    Ok(())
}

fn read_lines<P>(filename: P) -> io::Result<Lines<BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(BufReader::new(file).lines())
}
