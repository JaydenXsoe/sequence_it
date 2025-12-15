use rusqlite::{Connection, Error, Result, params};
use crate::Values;

pub fn db_conn(db_name: &str) -> Result<Connection, Error> {
    // Establish a connection to the SQLite database
    // and Creates a file ./"db_name" if not exists
    let conn = Connection::open(db_name)?;
    Ok(conn)
}

fn table_exists(conn: &Connection, table: &str) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(
        "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1"
    )?;

    Ok(stmt.exists([table])?)
}

pub fn create_table_if_not_exists(db_name: &str, conn: &Connection) -> Result<()> {
    // Create a table if it doesn't exist
    let exists = table_exists(conn, "gems")?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS gems (
            id INTEGER PRIMARY KEY,
            number INTEGER,
            date TEXT NOT NULL UNIQUE
        )",
        [],
    )?;

    if exists {
        println!("Table `gems` already existed");
    } else {
        println!("Created table `gems(id,num,date)` for DB: {}", db_name);
    }
    Ok(())
}

pub fn insert_entry(db_name: &str, entry: Values, conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO gems (number, date) VALUES (?1, ?2)",
        params![entry.num, entry.date],
    )?;

    println!("Inserted {:#?} into database: {}.", entry, db_name);

    Ok(())
}

pub fn get_entry(date: &str, conn: &Connection) -> Result<Values, Error> {
   let result: Values = conn.query_row(
    "SELECT date FROM gems WHERE date = (?1)",
    params![date],
    |row| Ok(Values {
        num: row.get(1)?,
        date: row.get(2)?,
    }),
   )?;
   Ok(result)
}

pub fn print_entry(entry: Values) {
    println!("{}, {}", entry.num, entry.date);
}