use std::collections::HashMap;

use qtbridge::QModelItem;

use super::kind::{LineKind, is_prompt_line};
use crate::hub::emulator::Row;

/// Written by hand because the derive would make the styled row a role, and a row has no QML form.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogLine {
    pub text: String,
    pub html: String,
    pub kind: String,
    pub hidden: bool,
    pub row: Row,
}

impl LogLine {
    pub fn new(text: String, html: String, row: Row, asked: &[String]) -> Self {
        Self {
            kind: LineKind::of(&text).as_str().to_owned(),
            hidden: is_prompt_line(&text, asked),
            text,
            html,
            row,
        }
    }

    pub fn printed(text: String, asked: &[String]) -> Self {
        Self::new(text, String::new(), Row::default(), asked)
    }

    pub fn error(text: String) -> Self {
        Self {
            kind: LineKind::Error.as_str().to_owned(),
            text,
            ..Self::default()
        }
    }
}

impl QModelItem for LogLine {
    type T0 = String;
    type T1 = String;
    type T2 = String;
    type T3 = bool;
    type T4 = ();
    type T5 = ();
    type T6 = ();
    type T7 = ();
    type T8 = ();
    type T9 = ();
    type T10 = ();
    type T11 = ();
    type T12 = ();
    type T13 = ();
    type T14 = ();

    fn get0(&self) -> Option<&String> {
        Some(&self.text)
    }

    fn get1(&self) -> Option<&String> {
        Some(&self.html)
    }

    fn get2(&self) -> Option<&String> {
        Some(&self.kind)
    }

    fn get3(&self) -> Option<&bool> {
        Some(&self.hidden)
    }

    fn set0(&mut self, value: String) {
        self.text = value;
    }

    fn set1(&mut self, value: String) {
        self.html = value;
    }

    fn set2(&mut self, value: String) {
        self.kind = value;
    }

    fn set3(&mut self, value: bool) {
        self.hidden = value;
    }

    fn role_names() -> HashMap<i32, String> {
        HashMap::from([
            (0_i32, "text".to_owned()),
            (1_i32, "html".to_owned()),
            (2_i32, "kind".to_owned()),
            (3_i32, "hidden".to_owned()),
        ])
    }
}
