use rusqlite::{Connection, Error, Result};
use inquire::{Confirm, Editor, Select, Text};

pub mod copy;
pub mod constants;
pub mod path_handler;
pub mod record;
pub mod db;
pub mod inquire_config;

use copy::copy_to_clipboard;
use db::{edit_record_in_database, insert_query_to_database, load_record_display, load_record_using_id};
use inquire_config::description_render_config;
use record::Record;

pub fn run_add_record_flow(conn: &Connection) -> Result<()>{
    let _title = Text::new("Title:").prompt().expect("Error reading title");
    let _hint = Text::new("Hint:").prompt().expect("Error reading hint");

    let _record_text = Editor::new("Query:")
        .with_formatter(&|submission| {
            let char_count = submission.chars().count();
            if char_count == 0 {
                String::from("<skipped>")
            } else if char_count <= 20 {
                submission.into()
            } else {
                let mut substr: String = submission.chars().take(17).collect();
                substr.push_str("...");
                substr
            }
        })
        .with_render_config(description_render_config())
        .prompt().expect("Error Reading query");

    let new_record = Record{
        id: 0,
        title: _title,
        hint: _hint,
        record_text: _record_text
    };

    insert_query_to_database(&conn, &new_record)?;

    println!("Record Addded Successfully!");

    let ans = Confirm::new("Do you want to add another record??")
            .with_default(false)
            .prompt();

    match ans {
        Ok(true) => run_add_record_flow(conn)?,
        Ok(false) => println!("Thanks!"),
        Err(_) => println!("Error with questionnaire, try again later"),
    }

    Ok(())
}


pub fn run_load_record_flow(conn: &Connection) -> Result<()>{
    let records = load_record_display(&conn)?;

    if records.len() < 1 {
        let ans = Confirm::new("No record in the database yet. Do you want to add a new one?")
            .with_default(false)
            .prompt();

        match ans {
            Ok(true) => run_add_record_flow(conn)?,
            Ok(false) => println!("Come back next time if you are ready to add a new record!"),
            Err(_) => println!("Error with questionnaire, try again later"),
        }

        return Ok(());
    }
    
    let record_display = Select::new("Select a record to copy", records)
        .prompt()
        .expect("Something went wrong when trying to select a record.");

    let record = match load_record_using_id(&conn, record_display.id) {
        None => {return  Err(Error::QueryReturnedNoRows);},
        Some(result) => result?
    };

    copy_to_clipboard(String::from(record.record_text));

    println!("Copied to clipboard successfully");

    Ok(())
}

pub fn run_edit_record_flow(conn: &Connection) -> Result<()> {
    let records = load_record_display(&conn)?;

    if records.len() < 1 {
        let ans = Confirm::new("No record in the database yet. Do you want to add a new one?")
            .with_default(false)
            .prompt();

        match ans {
            Ok(true) => run_add_record_flow(conn)?,
            Ok(false) => println!("Come back next time if you are ready to add a new record!"),
            Err(_) => println!("Error with questionnaire, try again later"),
        }

        return Ok(());
    }
    
    let record_display = Select::new("Select a record to edit", records)
        .prompt()
        .expect("Something went wrong when trying to select a record.");

    let record = match load_record_using_id(&conn, record_display.id) {
        None => {return  Err(Error::QueryReturnedNoRows);},
        Some(result) => result?
    };

    let _title = Text::new("Title:").with_initial_value(&record.title).prompt().expect("Error reading title");
    let _hint = Text::new("Hint:").with_initial_value(&record.hint).prompt().expect("Error reading hint");

    let _record_text = Editor::new("Query:")
        .with_predefined_text(&record.record_text)
        .with_formatter(&|submission| {
            let char_count = submission.chars().count();
            if char_count == 0 {
                String::from("<skipped>")
            } else if char_count <= 20 {
                submission.into()
            } else {
                let mut substr: String = submission.chars().take(17).collect();
                substr.push_str("...");
                substr
            }
        })
        .with_render_config(description_render_config())
        .prompt().expect("Error Reading query");

    let updated_record = Record{
        id: record.id,
        title: _title,
        hint: _hint,
        record_text: _record_text
    };

    edit_record_in_database(conn, &updated_record)?;

    println!("Record updated successfully");

    let ans = Confirm::new("Do you want to update another record??")
            .with_default(false)
            .prompt();

    match ans {
        Ok(true) => run_edit_record_flow(conn)?,
        Ok(false) => println!("Thanks!"),
        Err(_) => println!("Error with questionnaire, try again later"),
    }

    Ok(())
}