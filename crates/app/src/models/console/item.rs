use std::collections::HashMap;

use qtbridge::QModelItem;

use crate::hub::emulator::Row;

/// Written by hand because the derive would make the styled row a role, and a row has no QML form.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogLine {
    pub text: String,
    pub html: String,
    pub row: Row,
}

impl QModelItem for LogLine {
    type T0 = String;
    type T1 = String;
    type T2 = ();
    type T3 = ();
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

    fn set0(&mut self, value: String) {
        self.text = value;
    }

    fn set1(&mut self, value: String) {
        self.html = value;
    }

    fn role_names() -> HashMap<i32, String> {
        HashMap::from([(0_i32, "text".to_owned()), (1_i32, "html".to_owned())])
    }
}
