use rusqlite::{Connection, Result};

use crate::{
    constants::{
        CREATE_RECORDS_TABLE_QUERY, GET_RECORDS_QUERY, GET_RECORD_DISPLAYS_QUERY, GET_RECORD_QUERY, INSERT_RECORD_QUERY, UPDATE_RECORD_QUERY
    },
    path_handler::get_queries_db_file_path, 
    record::{Record, RecordDisplay}};

pub fn initialize_database_connection() ->  Result<Connection> {
    let queries_db_path = get_queries_db_file_path().unwrap();

    let conn = Connection::open(queries_db_path)?;

    conn.execute(CREATE_RECORDS_TABLE_QUERY,
        (), // empty list of parameters.
    )?;

    Ok(conn)
}

pub fn insert_query_to_database(conn: &Connection, query: &Record) -> Result<()> {
    conn.execute(
        INSERT_RECORD_QUERY,
        (&query.title, &query.hint, &query.record_text)
    ).map(|_| ())
}

pub fn edit_record_in_database(conn: &Connection, updated_record: &Record) -> Result<()> {
    conn.execute(
        UPDATE_RECORD_QUERY,
        (&updated_record.id, &updated_record.title, &updated_record.hint, &updated_record.record_text)
    ).map(|_| ())
}

pub fn load_record_display(conn: &Connection) -> Result<Vec<RecordDisplay>> {
    let mut stmt = conn.prepare(GET_RECORD_DISPLAYS_QUERY)?;

    let record_iter = stmt.query_map([], |row| {
        Ok(RecordDisplay {
            id: row.get(0)?,
            title: row.get(1)?,
            hint: row.get(2)?
        })
    })?;

    let mut records: Vec<RecordDisplay> = vec![];

    for record in record_iter {
        records.push(record?);
    }

    Ok(records)
}

pub fn load_queries(conn: &Connection) -> Result<Vec<Record>> {
    let mut stmt = conn.prepare(GET_RECORDS_QUERY)?;

    let query_iter = stmt.query_map([], |row| {
        Ok(Record {
            id: row.get(0)?,
            title: row.get(1)?,
            hint: row.get(2)?,
            record_text: row.get(3)?
        })
    })?;

    let mut queries: Vec<Record> = vec![];

    for query in query_iter {
        queries.push(query?);
    }

    Ok(queries)
}

pub fn load_record_using_id(conn: &Connection, id: i32) -> Option<Result<Record>> {
    let mut stmt = match conn.prepare(GET_RECORD_QUERY) {
        Ok(stmt) => stmt,
        Err(e) => {return Some(Err(e))}
    };

    let mut query_iter = match stmt.query_map([id], |row| {
        Ok(Record {
            id: row.get(0)?,
            title: row.get(1)?,
            hint: row.get(2)?,
            record_text: row.get(3)?
        })
    }) {
        Ok(iter) => iter,
        Err(e) => {return Some(Err(e))}
    };

    query_iter.next()
}