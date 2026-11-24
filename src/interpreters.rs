use std::collections::VecDeque;
use crate::{
    data::Data,
    instructions::{Instruction, Line, Operand},
    store::Store
};

pub struct Interpreter {
    lines: VecDeque<Line>,
    current_line: Option<usize>,
    accumulator: i32,
    store: Store,
    data: Data,

}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            lines: VecDeque::new(),
            current_line: None,
            accumulator: 0,
            store: Store::new(),
            data: Data::new(),
        }
    }
}

impl Interpreter {
    pub fn add_instructions(&mut self, instructions: Vec<Line>) {
        if !instructions.is_empty() {
            instructions.into_iter().for_each(|l| self.lines.push_back(l));
            self.current_line = Some(0);
        }
    }
    pub fn add_data(&mut self, data: Vec<i32>) {
        self.data.add_data(data);
    }
    pub fn execute(&mut self) -> Result<(), String> {
        while let Some(current_line) = self.current_line {
            if let Some(line) = self.lines.get(current_line) {
                match line.instruction() {
                    Instruction::Load(operand) => self.load(&operand),
                    Instruction::Store(operand) => self.store(&operand),
                    Instruction::Add(operand) => self.add(&operand),
                    Instruction::Subtract(operand) => self.subtract(&operand),
                    Instruction::Multiply(operand) => self.multiply(&operand),
                    Instruction::Divide(operand) => self.divide(&operand),
                    Instruction::Print(operand) => self.print(&operand),
                    Instruction::Line => self.line(),
                    Instruction::In => self.r#in(),
                    Instruction::Out => self.out(),
                    Instruction::Jump(operand) => self.jump(&operand),
                    Instruction::JumpIfZero(operand) => self.jump_if_zero(&operand),
                    Instruction::JumpIfNegative(operand) => self.jump_if_negative(&operand),
                    Instruction::Halt => self.halt(),
                }
            }
        }

        Ok(())
    }
}

// Instruction methods.
impl Interpreter {
    fn next_line(&mut self) {
        if let Some(current_line) = self.current_line {
            self.current_line = Some(current_line + 1);
        }
    }
    fn get_line_with_label(&self, label: &str) -> Option<usize> {
        if let Some(line) = self.lines.iter()
            .enumerate()
            .find(|ll| ll.1.label()==Some(label.into())) {
            return Some(line.0)
        }
        None
    }
    fn load(&mut self, operand: &Operand) {
        if let Operand::Constant(value) = operand {
            self.accumulator = *value;
        }
        if let Operand::Label(label) = operand {
            match self.store.load(label) {
                Some(value) => self.accumulator = *value,
                None => ()
            }
        }
        self.next_line();
    }
    fn store(&mut self, operand: &Operand) {
        if let Operand::Label(label) = operand {
            self.store.store(label, self.accumulator);
        }
        self.next_line();
    }
    fn add(&mut self, operand: &Operand) {
        if let Operand::Constant(value) = operand {
            self.accumulator += value;
        }
        if let Operand::Label(label) = operand {
            match self.store.load(label) {
                Some(value) => self.accumulator += value,
                None => ()
            }
        }
        self.next_line();
    }
    fn subtract(&mut self, operand: &Operand) {
        if let Operand::Constant(value) = operand {
            self.accumulator -= value;
        }
        if let Operand::Label(label) = operand {
            match self.store.load(label) {
                Some(value) => self.accumulator -= value,
                None => ()
            }
        }
        self.next_line();
    }
    fn multiply(&mut self, operand: &Operand) {
        if let Operand::Constant(value) = operand {
            self.accumulator *= value;
        }
        if let Operand::Label(label) = operand {
            match self.store.load(label) {
                Some(value) => self.accumulator *= value,
                None => ()
            }
        }
        self.next_line();
    }
    fn divide(&mut self, operand: &Operand) {
        if let Operand::Constant(value) = operand {
            self.accumulator /= value;
        }
        if let Operand::Label(label) = operand {
            match self.store.load(label) {
                Some(value) => self.accumulator /= value,
                None => ()
            }
        }
        self.next_line();
    }
    fn r#in(&mut self) {
        if let Some(value) = self.data.next_datum() {
            self.accumulator = value;
        }

        self.next_line();
    }
    fn out(&mut self) {
        print!("{}", self.accumulator);
        self.next_line();
    }
    fn line(&mut self) {
        println!();
        self.next_line()
    }
    fn print(&mut self, operand: &Operand) {
        if let Operand::Text(text) = operand {
            print!("{}", text);
        }
        self.next_line()
    }
    fn jump(&mut self, operand: &Operand) {
        self.do_jump(operand);
    }

    fn do_jump(&mut self, operand: &Operand) {
        if let Operand::Label(label) = operand {
            if let Some(line) = self.get_line_with_label(label) {
                self.current_line = Some(line)
            }
        } else {
            self.next_line()
        }
    }

    fn jump_if_zero(&mut self, operand: &Operand) {
        if self.accumulator == 0 {
            self.do_jump(operand);
        } else {
            self.next_line()
        }
    }
    fn jump_if_negative(&mut self, operand: &Operand) {
        if self.accumulator < 0 {
            self.do_jump(operand);
        } else {
            self.next_line()
        }
    }
    fn halt(&mut self) {
        self.current_line = None;
    }
}

#[cfg(test)]
mod tests {
    use crate::instructions::{Instruction, Operand};
    use super::*;

    #[test]
    fn accumulator_test() {
        let interpreter = Interpreter::new();

        assert_eq!(0, interpreter.accumulator);
    }
    #[test]
    fn add_instructions_test() {
        let mut interpreter = Interpreter::new();

        let instructions = vec![
            Line::new(None, Instruction::Halt),
        ];
        interpreter.add_instructions(instructions);
        assert_eq!(Some(0), interpreter.current_line);
    }
    #[test]
    fn get_line_with_label_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Jump(Operand::Label("LABEL".into()))),
            Line::new(Some("LABEL".into()), Instruction::Print(Operand::Text("The value is: ".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);
        let label_line = interpreter.get_line_with_label("LABEL");

        assert_eq!(Some(2usize), label_line);
    }
    #[test]
    fn execute_store_with_label_load_add_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Store(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Add(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(20, interpreter.accumulator);
    }
    #[test]
    fn execute_store_with_label_load_subtract_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Store(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Subtract(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(0, interpreter.accumulator);
    }
    #[test]
    fn execute_store_with_label_load_multiply_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Store(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Multiply(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(100, interpreter.accumulator);
    }
    #[test]
    fn execute_store_with_label_load_divide_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Store(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Divide(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(1, interpreter.accumulator);
    }
    #[test]
    fn execute_load_add_out_halt_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Add(Operand::Constant(10))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(20, interpreter.accumulator);
    }
    #[test]
    fn execute_load_subtract_out_halt_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Subtract(Operand::Constant(10))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(0, interpreter.accumulator);
    }
    #[test]
    fn execute_load_multiply_out_halt_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Multiply(Operand::Constant(10))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(100, interpreter.accumulator);
    }
    #[test]
    fn execute_load_divide_out_halt_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Divide(Operand::Constant(10))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(1, interpreter.accumulator);
    }

    #[test]
    fn add_data_test() {
        let mut interpreter = Interpreter::new();

        interpreter.add_data(vec![0,1,2,3,4,5]);

        assert_eq!(Some(0), interpreter.data.next_datum());
        assert_eq!(Some(1), interpreter.data.next_datum());
        assert_eq!(Some(2), interpreter.data.next_datum());
        assert_eq!(Some(3), interpreter.data.next_datum());
        assert_eq!(Some(4), interpreter.data.next_datum());
        assert_eq!(Some(5), interpreter.data.next_datum());
        assert_eq!(None, interpreter.data.next_datum());
    }
    #[test]
    fn add_data_with_multiple_calls_test() {
        let mut interpreter = Interpreter::new();

        interpreter.add_data(vec![0]);
        interpreter.add_data(vec![1,2]);
        interpreter.add_data(vec![3,4,5]);

        assert_eq!(Some(0), interpreter.data.next_datum());
        assert_eq!(Some(1), interpreter.data.next_datum());
        assert_eq!(Some(2), interpreter.data.next_datum());
        assert_eq!(Some(3), interpreter.data.next_datum());
        assert_eq!(Some(4), interpreter.data.next_datum());
        assert_eq!(Some(5), interpreter.data.next_datum());
        assert_eq!(None, interpreter.data.next_datum());
    }
    #[test]
    fn in_data_test() {
        let instructions = vec![
            Line::new(None, Instruction::In),
            Line::new(None, Instruction::Halt),
        ];

        let mut interpreter = Interpreter::new();

        interpreter.add_data(vec![25]);

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(25, interpreter.accumulator);
    }
    #[test]
    fn in_many_data_test() {
        let instructions = vec![
            Line::new(None, Instruction::In),
            Line::new(None, Instruction::In),
            Line::new(None, Instruction::In),
            Line::new(None, Instruction::Halt),
        ];

        let mut interpreter = Interpreter::new();

        interpreter.add_data(vec![25,30,40]);

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(40, interpreter.accumulator);
    }
    #[test]
    fn execute_load_label_divide_out_halt_test() {
        let instructions = vec![
            Line::new(None, Instruction::Add(Operand::Constant(10))),
            Line::new(None, Instruction::Store(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Add(Operand::Constant(10))),
            Line::new(None, Instruction::Load(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Divide(Operand::Constant(10))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(1, interpreter.accumulator);
    }
    #[test]
    fn execute_load_divide_print_line_out_halt_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Divide(Operand::Constant(10))),
            Line::new(None, Instruction::Print(Operand::Text("The value is: ".into()))),
            Line::new(None, Instruction::Line),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(1, interpreter.accumulator);
    }
    #[test]
    fn execute_jump_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(10))),
            Line::new(None, Instruction::Jump(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Divide(Operand::Constant(10))),
            Line::new(Some("LABEL".into()), Instruction::Print(Operand::Text("The value is: ".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(10, interpreter.accumulator);
    }
    #[test]
    fn execute_jump_if_zero_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(0))),
            Line::new(None, Instruction::JumpIfZero(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Divide(Operand::Constant(10))),
            Line::new(Some("LABEL".into()), Instruction::Print(Operand::Text("The value is: ".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(0, interpreter.accumulator);
    }
    #[test]
    fn execute_jump_if_negative_test() {
        let instructions = vec![
            Line::new(None, Instruction::Load(Operand::Constant(-10))),
            Line::new(None, Instruction::JumpIfNegative(Operand::Label("LABEL".into()))),
            Line::new(None, Instruction::Divide(Operand::Constant(10))),
            Line::new(Some("LABEL".into()), Instruction::Print(Operand::Text("The value is: ".into()))),
            Line::new(None, Instruction::Out),
            Line::new(None, Instruction::Halt),
        ];
        let mut interpreter = Interpreter::new();

        interpreter.add_instructions(instructions);

        assert!(interpreter.execute().is_ok());
        assert_eq!(-10, interpreter.accumulator);
    }
}