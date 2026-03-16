use std::fmt;

#[derive(Debug)]
pub struct Record {
    pub id: i32,
    pub title: String,
    pub hint: String,
    pub record_text: String,
}

#[derive(Debug)]
pub struct RecordDisplay {
    pub id: i32,
    pub title: String,
    pub hint: String,
}

impl fmt::Display for RecordDisplay {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut hint_text = String::from("");

        if self.hint != "" {
            hint_text = String::from(format!("\x1b[3m({})\x1b[0m", self.hint));
        }

        write!(f, "{} {}", self.title, hint_text)
    }
}

impl fmt::Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut hint_text = String::from("");

        if self.hint != "" {
            hint_text = String::from(format!("\x1b[3m({})\x1b[0m", self.hint));
        }

        write!(f, "{} {}", self.title, hint_text)
    }
}