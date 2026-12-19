use crate::tokens::Instructions;
use regex::{self, Regex};

// Ignored
pub const COMMENT: &'static str = r"^\*\*|\*C|\(";
pub const NAME: &'static str = r"^[A-Za-z0-9_]+$";
// Data delimiters
pub const DATA_START: &'static str = "^%";
pub const DATA_END: &'static str = r"^\*";
// Code line
pub const LINE: &'static str =
    r#"^([A-Z]+[A-Z0-9]+)*\s+([A-Z]{2,8})\s*([A-Z]+[A-Z0-9]+|[\-+]{1}[0-9]+|\".+\")*"#;
// Instructions
pub const NO_OPERAND: &'static str = "^IN|INC|DEC|OUT|LINE|HALT$";
pub const HAS_OPERAND: &'static str =
    "^LOAD|STORE|ADD|SUBTRACT|MULTIPLY|DIVIDE|JUMP|JIZERO|JINEG|PRINT$";
pub const CONSTANT_OPERAND: &'static str = "^LOAD|ADD|SUBTRACT|MULTIPLY|DIVIDE$";
pub const LABEL_OPERAND: &'static str =
    "^LOAD|STORE|ADD|SUBTRACT|MULTIPLY|DIVIDE|JUMP|JIZERO|JINEG$";
pub const TEXT_OPERAND: &'static str = "^PRINT$";
// Operands
pub const LABEL: &'static str = "[A-Z]+[A-Z0-9]+";
pub const CONSTANT: &'static str = r"[\-+]{1}[0-9]+";
pub const TEXT: &'static str = r#"\".+\""#;
// Data entries
pub const DATA: &'static str = r"[\-+]{1}[0-9]+";

pub fn is_comment(line: &str) -> bool {
    Regex::new(COMMENT).unwrap().is_match(line)
}
pub fn is_name(line: &str) -> bool {
    Regex::new(NAME).unwrap().is_match(line)
}
pub fn is_data_start(line: &str) -> bool {
    Regex::new(DATA_START).unwrap().is_match(line)
}
pub fn is_data_end(line: &str) -> bool {
    Regex::new(DATA_END).unwrap().is_match(line)
}

pub fn extract_lines_parts(line: &str) -> (Option<&str>, &str, Option<&str>) {
    let captures = Regex::new(LINE).unwrap().captures(line).unwrap();
    (
        captures.get(1).map_or(None, |m| Some(m.as_str())),
        captures.get(2).map_or("", |m| m.as_str()),
        captures.get(3).map_or(None, |m| Some(m.as_str())),
    )
}
pub fn extract_data(line: &str) -> Vec<Option<&str>> {
    line.split(' ')
        .filter(|m| !m.is_empty())
        .map(|m| {
            if Regex::new(DATA).unwrap().is_match(m) {
                Some(m)
            } else {
                None
            }
        })
        .collect()
}

#[derive(Debug, PartialEq)]
pub enum CesilParserError {
    UnknownInstruction,
    TooManyOperands,
    MissingOperand,
    InvalidOperand,
    MalformedData,
}

pub fn parse_line(line: &str) -> Result<(Option<&str>, Instructions), CesilParserError> {
    let extracted = extract_lines_parts(line);
    if unknown_instruction(extracted) {
        Err(CesilParserError::UnknownInstruction)
    } else if too_many_operands(extracted) {
        Err(CesilParserError::TooManyOperands)
    } else if missing_operand(extracted) {
        Err(CesilParserError::MissingOperand)
    } else if !takes_no_operand(extracted.1) && invalid_operand(extracted) {
        Err(CesilParserError::InvalidOperand)
    } else {
        if takes_no_operand(extracted.1) {
            parse_no_operand(extracted)
        } else {
            parse_with_operand(extracted)
        }
    }
}

fn parse_no_operand<'a>(
    extracted: (Option<&'a str>, &str, Option<&str>),
) -> Result<(Option<&'a str>, Instructions), CesilParserError> {
    match extracted.1 {
        "INC" => Ok((extracted.0, Instructions::Inc)),
        "IN" => Ok((extracted.0, Instructions::In)),
        "DEC" => Ok((extracted.0, Instructions::Dec)),
        "OUT" => Ok((extracted.0, Instructions::Out)),
        "LINE" => Ok((extracted.0, Instructions::Line)),
        "HALT" => Ok((extracted.0, Instructions::Halt)),
        _ => Err(CesilParserError::UnknownInstruction),
    }
}
fn parse_with_operand<'a>(
    extracted: (Option<&'a str>, &str, Option<&'a str>),
) -> Result<(Option<&'a str>, Instructions), CesilParserError> {
    match extracted.1 {
        "LOAD" if is_constant_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::LoadConstant(extracted.2.unwrap().parse::<i32>().unwrap()),
        )),
        "ADD" if is_constant_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::AddConstant(extracted.2.unwrap().parse::<i32>().unwrap()),
        )),
        "SUBTRACT" if is_constant_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::SubtractConstant(extracted.2.unwrap().parse::<i32>().unwrap()),
        )),
        "MULTIPLY" if is_constant_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::MultiplyConstant(extracted.2.unwrap().parse::<i32>().unwrap()),
        )),
        "DIVIDE" if is_constant_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::DivideConstant(extracted.2.unwrap().parse::<i32>().unwrap()),
        )),

        "LOAD" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::LoadLabel(String::from(extracted.2.unwrap())),
        )),
        "STORE" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::Store(String::from(extracted.2.unwrap())),
        )),
        "ADD" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::AddLabel(String::from(extracted.2.unwrap())),
        )),
        "SUBTRACT" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::SubtractLabel(String::from(extracted.2.unwrap())),
        )),
        "MULTIPLY" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::MultiplyLabel(String::from(extracted.2.unwrap())),
        )),
        "DIVIDE" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::DivideLabel(String::from(extracted.2.unwrap())),
        )),
        "JUMP" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::Jump(String::from(extracted.2.unwrap())),
        )),
        "JINEG" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::JumpIfNegative(String::from(extracted.2.unwrap())),
        )),
        "JIZERO" if is_label_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::JumpIfZero(String::from(extracted.2.unwrap())),
        )),

        "PRINT" if is_text_operand(extracted.2) => Ok((
            extracted.0,
            Instructions::Print(String::from(extracted.2.unwrap().trim_matches('\"'))),
        )),

        _ => Err(CesilParserError::UnknownInstruction),
    }
}

fn too_many_operands(extracted: (Option<&str>, &str, Option<&str>)) -> bool {
    if Regex::new(NO_OPERAND).unwrap().is_match(extracted.1) && extracted.2.is_some() {
        true
    } else {
        false
    }
}
fn missing_operand(extracted: (Option<&str>, &str, Option<&str>)) -> bool {
    if Regex::new(HAS_OPERAND).unwrap().is_match(extracted.1) && extracted.2.is_none() {
        true
    } else {
        false
    }
}
fn invalid_operand(extracted: (Option<&str>, &str, Option<&str>)) -> bool {
    !(is_constant_operand(extracted.2) && takes_constant_operand(extracted.1)
        || is_label_operand(extracted.2) && takes_label_operand(extracted.1)
        || is_text_operand(extracted.2) && takes_text_operand(extracted.1))
}
fn unknown_instruction(extracted: (Option<&str>, &str, Option<&str>)) -> bool {
    !(Regex::new(HAS_OPERAND).unwrap().is_match(extracted.1)
        || Regex::new(NO_OPERAND).unwrap().is_match(extracted.1))
}

fn is_constant_operand(operand: Option<&str>) -> bool {
    Regex::new(CONSTANT).unwrap().is_match(operand.unwrap())
}
fn is_label_operand(operand: Option<&str>) -> bool {
    Regex::new(LABEL).unwrap().is_match(operand.unwrap())
}
fn is_text_operand(operand: Option<&str>) -> bool {
    Regex::new(TEXT).unwrap().is_match(operand.unwrap())
}

fn takes_no_operand(instruction: &str) -> bool {
    Regex::new(NO_OPERAND).unwrap().is_match(instruction)
}
fn takes_label_operand(instruction: &str) -> bool {
    Regex::new(LABEL_OPERAND).unwrap().is_match(instruction)
}
fn takes_constant_operand(instruction: &str) -> bool {
    Regex::new(CONSTANT_OPERAND).unwrap().is_match(instruction)
}
fn takes_text_operand(instruction: &str) -> bool {
    Regex::new(TEXT_OPERAND).unwrap().is_match(instruction)
}

pub fn parse_data(line: &str) -> Result<Vec<i32>, CesilParserError> {
    let extracted = extract_data(line);
    if extracted.contains(&None) {
        Err(CesilParserError::MalformedData)
    } else {
        Ok(extracted
            .into_iter()
            .map(|m| m.unwrap().parse::<i32>().unwrap())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn is_comment_tests() {
        assert!(is_comment("** a comment"));
        assert!(is_comment("**a comment"));
        assert!(is_comment("*C a comment"));
        assert!(is_comment("( a comment"));
        assert!(is_comment("(a comment"));

        assert!(!is_comment("a comment"));
    }
    #[test]
    fn is_name_tests() {
        assert!(is_name("NAME"));
        assert!(is_name("THIS2THAT"));
        assert!(is_name("PROGRAM_NAME"));

        assert!(!is_name("Bad name"));
    }
    #[test]
    fn is_data_start_test() {
        assert!(is_data_start("%"));

        assert!(!is_data_start("DATA_START"));
        assert!(!is_data_start("*"));
    }
    #[test]
    fn is_data_end_test() {
        assert!(is_data_end("*"));

        assert!(!is_data_end("DATA_START"));
        assert!(!is_data_end("%"));
    }

    #[test]
    fn extract_lines_parts_no_label_instruction_no_operand() {
        assert_matches!(extract_lines_parts("     IN"), (None, "IN", None));
    }
    #[test]
    fn extract_lines_parts_no_label_inc_instruction_no_operand() {
        assert_matches!(extract_lines_parts("     INC"), (None, "INC", None));
    }
    #[test]
    fn extract_lines_parts_label_instruction_no_operand() {
        assert_matches!(
            extract_lines_parts("LABEL     IN"),
            (Some("LABEL"), "IN", None)
        );
    }
    #[test]
    fn extract_lines_parts_no_label_instruction_constant_operand() {
        assert_matches!(
            extract_lines_parts("     LOAD   +10"),
            (None, "LOAD", Some("+10"))
        );
    }
    #[test]
    fn extract_lines_parts_no_label_instruction_label_operand() {
        assert_matches!(
            extract_lines_parts("     LOAD   LOC"),
            (None, "LOAD", Some("LOC"))
        );
    }
    #[test]
    fn extract_lines_parts_no_label_instruction_text_operand() {
        assert_matches!(
            extract_lines_parts(r#"     PRINT   "Text""#),
            (None, "PRINT", Some("\"Text\""))
        );
    }
    #[test]
    fn extract_lines_parts_label_instruction_constant_operand() {
        assert_matches!(
            extract_lines_parts("LABEL  LOAD   +10"),
            (Some("LABEL"), "LOAD", Some("+10"))
        );
    }
    #[test]
    fn extract_lines_parts_label_instruction_label_operand() {
        assert_matches!(
            extract_lines_parts("LABEL  LOAD   LOC"),
            (Some("LABEL"), "LOAD", Some("LOC"))
        );
    }
    #[test]
    fn extract_lines_parts_label_instruction_text_operand() {
        assert_matches!(
            extract_lines_parts(r#"LABEL  PRINT   "Text""#),
            (Some("LABEL"), "PRINT", Some("\"Text\""))
        );
    }

    #[test]
    fn extract_datum_tests() {
        assert_eq!(extract_data("+10"), vec![Some("+10")]);
        assert_eq!(extract_data("-10"), vec![Some("-10")]);
    }
    #[test]
    fn extract_data_tests() {
        assert_eq!(
            extract_data("+10 -10 +123 -123"),
            vec![Some("+10"), Some("-10"), Some("+123"), Some("-123")]
        );
    }
    #[test]
    fn extract_data_with_extra_spaces_tests() {
        assert_eq!(
            extract_data("+10   -10  +123   -123"),
            vec![Some("+10"), Some("-10"), Some("+123"), Some("-123")]
        );
    }
    #[test]
    fn extract_data_with_malformed_datum_tests() {
        assert_eq!(
            extract_data("+10   10  123   -123"),
            vec![Some("+10"), None, None, Some("-123")]
        );
    }

    #[test]
    fn parse_fails_if_unknown_instruction() {
        assert_matches!(
            parse_line("   NAC"),
            Err(CesilParserError::UnknownInstruction)
        );
    }
    #[test]
    fn parse_fails_if_too_many_operands() {
        assert_matches!(
            parse_line("   IN   BAD"),
            Err(CesilParserError::TooManyOperands)
        );
        assert_matches!(
            parse_line("   OUT   BAD"),
            Err(CesilParserError::TooManyOperands)
        );
        assert_matches!(
            parse_line("   LINE   BAD"),
            Err(CesilParserError::TooManyOperands)
        );
        assert_matches!(
            parse_line("   HALT   BAD"),
            Err(CesilParserError::TooManyOperands)
        );
    }
    #[test]
    fn parse_fails_if_missing_operands() {
        assert_matches!(parse_line("   LOAD"), Err(CesilParserError::MissingOperand));
    }
    #[test]
    fn parse_fails_if_invalid_operands() {
        assert_matches!(
            parse_line("   STORE +10"),
            Err(CesilParserError::InvalidOperand)
        );
        assert_matches!(
            parse_line("   JUMP +10"),
            Err(CesilParserError::InvalidOperand)
        );
        assert_matches!(
            parse_line("   PRINT +10"),
            Err(CesilParserError::InvalidOperand)
        );
    }
    #[test]
    fn parse_no_operand_without_label_test() {
        // Fix operand.unwrap() check in validation methods.
        assert_matches!(parse_line("   IN"), Ok((None, Instructions::In)));
        assert_matches!(parse_line("   INC"), Ok((None, Instructions::Inc)));
        assert_matches!(parse_line("   OUT"), Ok((None, Instructions::Out)));
        assert_matches!(parse_line("   LINE"), Ok((None, Instructions::Line)));
        assert_matches!(parse_line("   HALT"), Ok((None, Instructions::Halt)));
    }
    #[test]
    fn parse_no_operand_with_label_test() {
        // Fix operand.unwrap() check in validation methods.
        assert_matches!(
            parse_line("LABEL   IN"),
            Ok((Some("LABEL"), Instructions::In))
        );
        assert_matches!(
            parse_line("LABEL   INC"),
            Ok((Some("LABEL"), Instructions::Inc))
        );
        assert_matches!(
            parse_line("LABEL   OUT"),
            Ok((Some("LABEL"), Instructions::Out))
        );
        assert_matches!(
            parse_line("LABEL   LINE"),
            Ok((Some("LABEL"), Instructions::Line))
        );
        assert_matches!(
            parse_line("LABEL   HALT"),
            Ok((Some("LABEL"), Instructions::Halt))
        );
    }
    #[test]
    fn parse_with_constant_operand_without_label_test() {
        // Fix operand.unwrap() check in validation methods.
        assert_matches!(
            parse_line("   LOAD      +10"),
            Ok((None, Instructions::LoadConstant(10)))
        );
        assert_matches!(
            parse_line("   ADD       +10"),
            Ok((None, Instructions::AddConstant(10)))
        );
        assert_matches!(
            parse_line("   SUBTRACT  +10"),
            Ok((None, Instructions::SubtractConstant(10)))
        );
        assert_matches!(
            parse_line("   MULTIPLY  +10"),
            Ok((None, Instructions::MultiplyConstant(10)))
        );
        assert_matches!(
            parse_line("   DIVIDE    +10"),
            Ok((None, Instructions::DivideConstant(10)))
        );
    }
    #[test]
    fn parse_with_constant_operand_with_label_test() {
        // Fix operand.unwrap() check in validation methods.
        assert_matches!(
            parse_line("LABEL   LOAD      +10"),
            Ok((Some("LABEL"), Instructions::LoadConstant(10)))
        );
        assert_matches!(
            parse_line("LABEL   ADD       +10"),
            Ok((Some("LABEL"), Instructions::AddConstant(10)))
        );
        assert_matches!(
            parse_line("LABEL   SUBTRACT  +10"),
            Ok((Some("LABEL"), Instructions::SubtractConstant(10)))
        );
        assert_matches!(
            parse_line("LABEL   MULTIPLY  +10"),
            Ok((Some("LABEL"), Instructions::MultiplyConstant(10)))
        );
        assert_matches!(
            parse_line("LABEL   DIVIDE    +10"),
            Ok((Some("LABEL"), Instructions::DivideConstant(10)))
        );
    }
    #[test]
    fn parse_with_label_operand_without_label_test() {
        // Fix operand.unwrap() check in validation methods.
        let label = String::from("STORE");
        assert_matches!(
            parse_line("   LOAD      STORE"),
            Ok((None, Instructions::LoadLabel(label)))
        );
        assert_matches!(
            parse_line("   STORE     STORE"),
            Ok((None, Instructions::Store(label)))
        );
        assert_matches!(
            parse_line("   ADD       STORE"),
            Ok((None, Instructions::AddLabel(label)))
        );
        assert_matches!(
            parse_line("   SUBTRACT  STORE"),
            Ok((None, Instructions::SubtractLabel(label)))
        );
        assert_matches!(
            parse_line("   MULTIPLY  STORE"),
            Ok((None, Instructions::MultiplyLabel(label)))
        );
        assert_matches!(
            parse_line("   DIVIDE    STORE"),
            Ok((None, Instructions::DivideLabel(label)))
        );
        assert_matches!(
            parse_line("   JUMP      STORE"),
            Ok((None, Instructions::Jump(label)))
        );
        assert_matches!(
            parse_line("   JINEG     STORE"),
            Ok((None, Instructions::JumpIfNegative(label)))
        );
        assert_matches!(
            parse_line("   JIZERO    STORE"),
            Ok((None, Instructions::JumpIfZero(label)))
        );
    }
    #[test]
    fn parse_with_label_operand_with_label_test() {
        // Fix operand.unwrap() check in validation methods.
        let label = String::from("STORE");
        assert_matches!(
            parse_line("LABEL   LOAD      STORE"),
            Ok((Some("LABEL"), Instructions::LoadLabel(label)))
        );
        assert_matches!(
            parse_line("LABEL   STORE     STORE"),
            Ok((Some("LABEL"), Instructions::Store(label)))
        );
        assert_matches!(
            parse_line("LABEL   ADD       STORE"),
            Ok((Some("LABEL"), Instructions::AddLabel(label)))
        );
        assert_matches!(
            parse_line("LABEL   SUBTRACT  STORE"),
            Ok((Some("LABEL"), Instructions::SubtractLabel(label)))
        );
        assert_matches!(
            parse_line("LABEL   MULTIPLY  STORE"),
            Ok((Some("LABEL"), Instructions::MultiplyLabel(label)))
        );
        assert_matches!(
            parse_line("LABEL   DIVIDE    STORE"),
            Ok((Some("LABEL"), Instructions::DivideLabel(label)))
        );
    }

    #[test]
    fn parse_data_with_valid_data() {
        // Fix operand.unwrap() check in validation methods.
        assert_eq!(
            parse_data("+10 +0 -23 -56 +156"),
            Ok(vec![10, 0, -23, -56, 156])
        );
    }
    #[test]
    fn parse_data_with_invalid_data() {
        // Fix operand.unwrap() check in validation methods.
        assert_matches!(
            parse_data("+10 +0 23 -56 +156"),
            Err(CesilParserError::MalformedData)
        );
    }

    #[test]
    fn parse_with_text_operand_without_label_test() {
        // Fix operand.unwrap() check in validation methods.
        let text = String::from("TEXT");
        assert_matches!(
            parse_line(r#"   PRINT      "TEXT""#),
            Ok((None, Instructions::Print(label)))
        );
    }

    #[test]
    fn is_constant_operand_tests() {
        assert!(is_constant_operand(Some("+10")));
        assert!(!is_constant_operand(Some("LABEL")));
    }
    #[test]
    fn is_label_operand_tests() {
        assert!(!is_label_operand(Some("+10")));
        assert!(is_label_operand(Some("LABEL")));
    }
    #[test]
    fn is_text_operand_tests() {
        assert!(!is_text_operand(Some("+10")));
        assert!(!is_text_operand(Some("LABEL")));
        assert!(is_text_operand(Some("\"TEXT\"")));
    }

    #[test]
    fn takes_label_operand_tests() {
        assert!(takes_label_operand("LOAD"));
        assert!(takes_label_operand("ADD"));
        assert!(!takes_label_operand("PRINT"))
    }
    #[test]
    fn takes_constant_operand_tests() {
        assert!(takes_constant_operand("LOAD"));
        assert!(takes_constant_operand("ADD"));
        assert!(!takes_constant_operand("JUMP"));
    }
    #[test]
    fn takes_text_operand_tests() {
        assert!(takes_text_operand("PRINT"));
        assert!(!takes_text_operand("ADD"));
    }
    #[test]
    fn takes_no_operand_tests() {
        assert!(takes_no_operand("IN"));
        assert!(!takes_no_operand("PRINT"));
        assert!(!takes_no_operand("ADD"));
    }
}
