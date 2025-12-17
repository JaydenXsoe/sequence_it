use rusqlite::{Connection, Error, Result, params};
use chrono::{Duration, NaiveDate};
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
    let exists = table_exists(&conn, "gems")?;

    match exists {
        true => { println!("\n*** Table `gems` already exists ***\n"); Ok(()) },
        false => { let query= 
            "CREATE TABLE IF NOT EXISTS gems (
            id INTEGER PRIMARY KEY,
            number INTEGER NOT NULL,
            date TEXT NOT NULL UNIQUE,
            days_left INTEGER NOT NULL
            )";

            conn.execute(query, 
            [],)?;
            println!("*** Created table `gems(id,num,date)` for DB: {} ***", db_name); 
            Ok(()) }
        }
}

/*
fn decrement_counter_and_cleanup(conn: &mut Connection, days_left: i32) -> Result<()> {
    // Begin a transaction
    let tx = conn.transaction()?;

    // Decrement the counter, ensuring it doesn't drop below zero if desired
    // (Optional): Add 'AND count > 0' to prevent negative counts
    tx.execute(
        "UPDATE gems SET count = count - 1 WHERE days_left = ?1",
        params![days_left],
    )?;

    tx.commit()
}
*/

#[derive(Debug)]
pub struct Entry {
    //id: i32,
    pub date: String,
    pub num: i32,
    pub days_left: i32,
}

impl Entry {
    pub fn insert_entry(entry: Entry, conn: &Connection) -> Result<()> {
        conn.execute(
            "INSERT INTO gems (date, number, days_left) VALUES (?1, ?2, ?3)",
            params![entry.date, entry.num, entry.days_left],
        )?;
        println!("Inserted {:#?}", entry);

        Ok(())
    }

    pub fn get_entry(date: &str, conn: &Connection) -> Result<Entry, Error> {
       let result: Entry = conn.query_row(
        "SELECT date, number, days_left FROM gems WHERE date = ?1",
        params![date],
        |row| Ok(Entry {
            date: row.get(0)?,
            num: row.get(1)?,
            days_left: row.get(2)?,
        }),
       )?;
       Ok(result)
    }

    pub fn get_last_row(conn: &Connection) -> Result<Entry, Error> {
        // Construct the SQL query string
        let query = format!("SELECT date, number, days_left FROM gems ORDER BY number DESC LIMIT 1");

        // Execute the query and retrieve the single result
        let last_row = conn.query_row(
            &query, 
            [], 
            |row| 
            Ok( Entry{
            date: row.get(0)?,
            num: row.get(1)?,
            days_left: row.get(2)?,
        }))?;
        Ok(last_row)
    }

    pub fn get_days_left(last_row: Entry) -> i32 {
        let days_left = last_row.days_left;
        days_left
    }

    pub fn get_last_date(last_row: Entry) -> String {
        let last_date: String = last_row.date;
        last_date
    }

    pub fn get_last_num(last_row: Entry) -> i32 {
        let last_num: i32 = last_row.num;
        last_num
    }

    pub fn get_all_entries(conn: &Connection) -> Result<()> {
        let mut stmt = conn.prepare("SELECT date, number, days_left FROM gems")?;

        let entries_iter = stmt.query_map(
            params![],
           |row| Ok(Entry {
            date: row.get(0)?,
            num: row.get(1)?,
            days_left: row.get(2)?,
        }))?;

       let entries: Result<Vec<Entry>> = entries_iter.collect();

        // Handle errors and print the results
        println!("\n### PRINTING ALL ENTRIES IN gemstore.db ###");
        match entries {
            Ok(all_entries) => {
                for entry in all_entries {
                    println!("Date: {:?}, Number: {:?}, Days_Left: {}", entry.date, entry.num, entry.days_left);
                }
            }
            Err(e) => {
                eprintln!("Error fetching entries: {}", e);
            }
        }

        Ok(())
    }

    pub fn print_entry(entry: Entry) {
        println!("{:#?}", entry);
    }

    pub fn calculate_dates_difference(conn: &Connection) -> Result<i32> {
        let last_row = Entry::get_last_row(conn)?;
        let last_date = Values::string_to_naivedate(last_row.date);
        let today = Values::string_to_naivedate(Values::gen_date());
        Ok((today - last_date).num_days() as i32)
    }

    pub fn decrement_days_left(conn: &Connection, diff: i32) -> Result<i32> {
        let last_row = Entry::get_last_row(conn)?;
        // need to check for negative days
        Ok(last_row.days_left - diff)
    }

    pub fn calculate_dates_difference_test(date1: String, date2: String) -> i32 {
        let start_date: NaiveDate = Values::string_to_naivedate(date1);
        let end_date: NaiveDate = Values::string_to_naivedate(date2);
        let diff: Duration = end_date - start_date;
        diff.num_days().try_into().unwrap()
    }

}

/*
pub fn calculate_dates_difference_juliandays(conn: &Connection) -> i32 {
    let last_row = Entry::get_last_row(conn).unwrap(); 
    let last_julian_date = Entry::get_last_date(last_row);
    let date = Values::gen_date();
    let diff = date.into() - last_julian_date;
    diff
}
*/

pub fn count_rows(conn: &Connection) -> Result<i64> {
    // Construct the SQL query string
    let query = format!("SELECT COUNT(*) FROM gems");

    // Execute the query and retrieve the single result
    conn.query_row(&query, [], |row| {
        // Use row.get(0) to get the first (and only) column from the result row
        row.get(0)
    })
}
