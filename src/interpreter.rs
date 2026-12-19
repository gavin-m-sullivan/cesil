use crate::tokens::Instructions;
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub enum CesilInterpreterError {
    DuplicateLabel,
    NoInstructions,
    NoDataSupplied,
    NoSuchStore,
    NoSuchLabel,
    BadData,
    BadInstruction,
}

pub struct Interpreter {
    lines: VecDeque<Instructions>,
    labels: HashMap<String, usize>,
    data: VecDeque<i32>,
    accumulator: i32,
    store: HashMap<String, i32>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            lines: VecDeque::new(),
            labels: HashMap::new(),
            data: VecDeque::new(),
            accumulator: 0,
            store: HashMap::new(),
        }
    }
}
impl Interpreter {
    pub fn add_line(
        &mut self,
        line: (Option<&str>, Instructions),
    ) -> Result<(), CesilInterpreterError> {
        self.lines.push_back(line.1);
        if let Some(label) = line.0 {
            if self.labels.get(label).is_some() {
                return Err(CesilInterpreterError::DuplicateLabel);
            }
            self.labels.insert(label.into(), self.lines.len() - 1);
            return Ok(());
        }
        Ok(())
    }
    pub fn add_data(&mut self, data: &[i32]) -> Result<(), CesilInterpreterError> {
        if data.is_empty() {
            Err(CesilInterpreterError::NoDataSupplied)
        } else {
            data.into_iter().for_each(|d| self.data.push_back(*d));
            Ok(())
        }
    }

    pub fn execute(&mut self) -> Result<(), CesilInterpreterError> {
        if self.lines.is_empty() {
            Err(CesilInterpreterError::NoInstructions)
        } else {
            let mut executing_line = 0usize;
            loop {
                match self.lines.get(executing_line) {
                    Some(Instructions::Inc) => {
                        self.accumulator += 1;
                        executing_line += 1;
                    }
                    Some(Instructions::Dec) => {
                        self.accumulator -= 1;
                        executing_line += 1;
                    }
                    Some(Instructions::LoadConstant(constant)) => {
                        self.accumulator = *constant;
                        executing_line += 1;
                    }
                    Some(Instructions::LoadLabel(store)) => {
                        if let Some(value) = self.store.get(store) {
                            self.accumulator = *value;
                            executing_line += 1;
                        } else {
                            return Err(CesilInterpreterError::NoSuchStore);
                        }
                    }
                    Some(Instructions::In) => {
                        self.accumulator = self.data.pop_front().unwrap();
                        executing_line += 1;
                    }
                    Some(Instructions::Halt) => break Ok(()),
                    Some(Instructions::Out) => {
                        print!("{}", self.accumulator);
                        executing_line += 1;
                    }
                    Some(Instructions::Line) => {
                        println!();
                        executing_line += 1;
                    }
                    Some(Instructions::Store(store)) => {
                        self.store.insert(store.clone(), self.accumulator);
                        executing_line += 1;
                    }
                    Some(Instructions::AddLabel(store)) => {
                        if let Some(value) = self.store.get(store) {
                            self.accumulator += value;
                            executing_line += 1;
                        } else {
                            return Err(CesilInterpreterError::NoSuchStore);
                        }
                    }
                    Some(Instructions::AddConstant(constant)) => {
                        self.accumulator += constant;
                        executing_line += 1;
                    }
                    Some(Instructions::SubtractLabel(store)) => {
                        if let Some(value) = self.store.get(store) {
                            self.accumulator -= value;
                            executing_line += 1;
                        } else {
                            return Err(CesilInterpreterError::NoSuchStore);
                        }
                    }
                    Some(Instructions::SubtractConstant(constant)) => {
                        self.accumulator -= constant;
                        executing_line += 1;
                    }
                    Some(Instructions::MultiplyLabel(store)) => {
                        if let Some(value) = self.store.get(store) {
                            self.accumulator *= value;
                            executing_line += 1;
                        } else {
                            return Err(CesilInterpreterError::NoSuchStore);
                        }
                    }
                    Some(Instructions::MultiplyConstant(constant)) => {
                        self.accumulator *= constant;
                        executing_line += 1;
                    }
                    Some(Instructions::DivideLabel(store)) => {
                        if let Some(value) = self.store.get(store) {
                            self.accumulator /= value;
                            executing_line += 1;
                        } else {
                            return Err(CesilInterpreterError::NoSuchStore);
                        }
                    }
                    Some(Instructions::DivideConstant(constant)) => {
                        self.accumulator /= constant;
                        executing_line += 1;
                    }
                    Some(Instructions::Print(text)) => {
                        print!("{text}");
                        executing_line += 1;
                    }
                    Some(Instructions::Jump(label)) => {
                        if let Some(next_line) = self.labels.get(label) {
                            executing_line = *next_line;
                        } else {
                            return Err(CesilInterpreterError::NoSuchLabel);
                        }
                    }
                    Some(Instructions::JumpIfZero(label)) => {
                        if self.accumulator == 0 {
                            if let Some(next_line) = self.labels.get(label) {
                                executing_line = *next_line;
                            } else {
                                return Err(CesilInterpreterError::NoSuchLabel);
                            }
                        } else {
                            executing_line += 1;
                        }
                    }
                    Some(Instructions::JumpIfNegative(label)) => {
                        if self.accumulator < 0 {
                            if let Some(next_line) = self.labels.get(label) {
                                executing_line = *next_line;
                            } else {
                                return Err(CesilInterpreterError::NoSuchLabel);
                            }
                        } else {
                            executing_line += 1;
                        }
                    }
                    _ => panic!("Nonsense in CESIL!!"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::Instructions;
    use std::assert_matches;

    #[test]
    fn add_line_tests() {
        let mut sut = Interpreter::new();

        _ = sut.add_line((None, Instructions::LoadConstant(10)));
    }
    #[test]
    fn add_line_fails_if_duplicate_label_tests() {
        let mut sut = Interpreter::new();

        assert_matches!(
            sut.add_line((Some("LABEL"), Instructions::LoadConstant(10))),
            Ok(_)
        );
        assert_matches!(
            sut.add_line((Some("LABEL"), Instructions::LoadConstant(10))),
            Err(CesilInterpreterError::DuplicateLabel)
        );
    }
    #[test]
    fn add_line_successful() {
        let mut sut = Interpreter::new();

        assert_matches!(
            sut.add_line((Some("LABEL"), Instructions::LoadConstant(10))),
            Ok(_)
        );

        assert_eq!(sut.lines.len(), 1)
    }

    #[test]
    fn add_data_fails_if_no_data_tests() {
        let mut sut = Interpreter::new();
        let data: Vec<i32> = Vec::new();

        assert_matches!(
            sut.add_data(&data),
            Err(CesilInterpreterError::NoDataSupplied)
        );
    }
    #[test]
    fn add_data_successfully_tests() {
        let mut sut = Interpreter::new();
        let data1 = vec![10, 20, 30];
        let data2 = vec![40, 50, 60];

        assert_matches!(sut.add_data(&data1), Ok(()));
        assert_matches!(sut.add_data(&data2), Ok(()));

        assert_eq!(sut.data, vec![10, 20, 30, 40, 50, 60]);
    }

    #[test]
    fn execute_fails_if_no_instructions() {
        let mut sut = Interpreter::new();

        assert_matches!(sut.execute(), Err(CesilInterpreterError::NoInstructions));
    }
    #[test]
    fn execute_halt_tests() {
        let mut sut = Interpreter::new();
        _ = sut.add_line((None, Instructions::Halt));

        assert_matches!(sut.execute(), Ok(()));
    }
    #[test]
    fn execute_load_constant_halt_tests() {
        let mut sut = Interpreter::new();
        _ = sut.add_line((None, Instructions::LoadConstant(10)));
        _ = sut.add_line((None, Instructions::Halt));

        assert_matches!(sut.execute(), Ok(()));

        assert_eq!(sut.accumulator, 10);
    }
    #[test]
    fn execute_in_halt_tests() {
        let mut sut = Interpreter::new();
        _ = sut.add_line((None, Instructions::In));
        _ = sut.add_line((None, Instructions::Halt));
        _ = sut.add_data(&vec![10]);

        assert_matches!(sut.execute(), Ok(()));

        assert_eq!(sut.accumulator, 10);
    }
    #[test]
    fn execute_inc_halt_tests() {
        let mut sut = Interpreter::new();
        _ = sut.add_line((None, Instructions::In));
        _ = sut.add_line((None, Instructions::Inc));
        _ = sut.add_line((None, Instructions::Halt));
        _ = sut.add_data(&vec![10]);

        assert_matches!(sut.execute(), Ok(()));

        assert_eq!(sut.accumulator, 11);
    }
    #[test]
    fn execute_load_store_add_label_halt_tests() {
        let mut sut = Interpreter::new();
        _ = sut.add_line((None, Instructions::LoadConstant(10)));
        _ = sut.add_line((None, Instructions::Store("NUM".into())));
        _ = sut.add_line((None, Instructions::AddLabel("NUM".into())));
        _ = sut.add_line((None, Instructions::Halt));

        assert_matches!(sut.execute(), Ok(()));

        assert_eq!(sut.accumulator, 20);
    }
}
