use sequence_it::db::{db_conn,create_table_if_not_exists};
use sequence_it::terminal;

fn main() {
    let db_name = "gemstore.db";

    // Init: DB Sequence
    let conn = db_conn(&db_name).unwrap();
    create_table_if_not_exists(db_name, &conn).unwrap();

    // Terminal User Loop
    // Maybe better to run terminal loop within main and have all the db creation
    // functionality coded into main.
    terminal();
}
