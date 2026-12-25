use super::{OwnFiles, Request};

impl OwnFiles {
    pub fn plan_removal(&mut self, option: String, file: String) {
        self.request(Request::Remove {
            option: option.into(),
            file: file.into(),
        });
    }

    pub fn plan_expression(&mut self, option: String, file: String, text: String) {
        self.request(Request::Rewrite {
            option: option.into(),
            file: file.into(),
            text,
        });
    }
}
