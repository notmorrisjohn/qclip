use clap::Parser;
use qclip::{db::initialize_database_connection, run_add_record_flow, run_load_record_flow, run_edit_record_flow};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[clap(value_enum, default_value_t = Mode::Read)]
    mode: Mode
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum Mode {
    Add,
    Edit,
    Read
}

fn main() {
    let args = Args::parse();

    let conn = match initialize_database_connection() {
        Ok(conn) => conn,
        Err(e) => {
            panic!("{}", format!("Something went wrong when connecting to the database: {e}"))
        }
    };

    match &args.mode {
        Mode::Add => {
            match run_add_record_flow(&conn) {
                Ok(_) => (),
                Err(e) => {
                    panic!("{}", format!("Something went wrong when adding a record: {e}"))
                }
            }
        }

        Mode::Edit => {
            match run_edit_record_flow(&conn) {
                Ok(_) => (),
                Err(e) => {
                    panic!("{}", format!("Something went wrong when editing a record: {e}"))
                }
            }
        }

        Mode::Read => {
            match run_load_record_flow(&conn) {
                Ok(_) => (),
                Err(e) => {
                    panic!("{}", format!("Something went wrong when reading the records: {e}"))
                }
            }
        }
    }

}