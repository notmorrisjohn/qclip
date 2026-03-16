pub const DB_FILENAME: &str = "records.db";


pub const CREATE_RECORDS_TABLE_QUERY: &str = "CREATE TABLE IF NOT EXISTS records (
    id    INTEGER PRIMARY KEY,
    title  TEXT NOT NULL,
    hint  TEXT NOT NULL,
    record_text  TEXT NOT NULL
)";

pub const GET_RECORD_DISPLAYS_QUERY: &str = "SELECT id, title, hint FROM records";
pub const GET_RECORDS_QUERY: &str = "SELECT id, title, hint, record_text FROM records";
pub const GET_RECORD_QUERY: &str = "SELECT id, title, hint, record_text FROM records WHERE id = ?1";

pub const INSERT_RECORD_QUERY: &str = "INSERT INTO records (title, hint, record_text) VALUES (?1, ?2, ?3)";
pub const UPDATE_RECORD_QUERY: &str = "UPDATE records SET title = ?2, hint = ?3, record_text =?4 WHERE id = ?1 ";