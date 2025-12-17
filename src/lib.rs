pub mod db;
use rand::Rng;
use chrono::offset::Local;
use chrono::NaiveDate;
use rusqlite::Connection;
use std::io::{self, Write};
use db::{db_conn, create_table_if_not_exists, count_rows, Entry};

#[derive(Debug)]
pub struct Values {
    pub num: i32,
    pub date: String,
}

impl Values {
    pub fn gen_num() -> i32 {
        let mut rng = rand::rng();
        let num: i32 = rng.random_range(0..9);
        // return random number
        num
    }

    pub fn gen_date() -> String {
        // Get the current local date and time
        let date = Local::now();
        //let naive_date = date.date_naive();
        let dmy_date = format!("{}", date.format("%d-%m-%y"));
        //println!("Formatted date (dd-mm-yy): {}", dmy_date);
        dmy_date
    }

    /*
    pub fn naivedate_to_julianday(naive_date: NaiveDate) -> JulianDay {
        // Generate Julian Day from a chrono::NaiveDate
        let julian_day: JulianDay = JulianDay::from(naive_date);
        julian_day
    }
    */

    pub fn string_to_naivedate(date: String) -> NaiveDate {
        let format = "%d-%m-%Y";
        let naive_date = NaiveDate::parse_from_str(&date, format).unwrap();
        //println!("string to nd: {}", naive_date);
        naive_date
    }

    pub fn gen_values() -> Self {
        let num = Values::gen_num();
        let date = Values::gen_date();
        Self {num: num, date: date}
    }

    pub fn gen_values_for_offset(days_ago: i32) -> Self {
        //let date = today() - chrono::Duration::days(days_ago as i64);
        let today = Values::string_to_naivedate(Values::gen_date());
        let date =  today - chrono::Duration::days(days_ago as i64);
        let num = Values::gen_num(); // or deterministic logic
        Self { num: num, date: date.to_string() }
    }
}


pub fn print_num(num: i32) {
    print!("[Number]> ");
    io::stdout().flush().expect("Failed to flush stdout");
    println!("{}", num);
}

pub fn print_date(values: String) {
    print!("[Date]> ");
    io::stdout().flush().expect("Failed to flush stdout");
    println!("{}", values);
}

pub fn print_values(values: Values) {
    print!("[sequence_it]> ");
    io::stdout().flush().expect("Failed to flush stdout");
    println!("Number: {}, Date: {}", values.num, values.date);
}

pub fn user_input() -> String {
    let mut inp: String = String::new();

    print!("[sequence_it]> ");
    io::stdout().flush().expect("Failed to flush stdout");

    io::stdin()
        .read_line(&mut inp)
        .expect("Failed to get User Input");

    inp
}

pub fn print_help_dialogue() -> String {
    let help_dialogue = "
        .help = print help dialogue
        .exit = exit terminal
        .num = generate a random number
        .date = get todays date
        .get = get a single entry from db
        .get_all = display all entries in db
        .entry = generate an entry and insert into db\n";
    
    help_dialogue.to_string()
}

pub fn get_user_input_date() -> String {
    let mut inp: String = String::new();

    print!("[Enter date](dd-mm-yy): ");
    io::stdout().flush().expect("Failed to flush stdout");

    io::stdin()
        .read_line(&mut inp)
        .expect("Failed to get user input (date: dd-mm-yy)");

    inp
}

pub fn get_user_input_total_days() -> i32 {
    let mut inp: String = String::new();

    println!("Enter total days to gen numbers: ");
    io::stdout().flush().expect("Failed to flush stdout");

    io::stdin()
        .read_line(&mut inp)
        .expect("Failed to get user input");

    inp.trim().parse().expect("failed to parse String to i32")
}

/*
pub fn adjust_total_days_left(conn: &Connection) {
    //let total_nums: i64 = count_rows(conn).unwrap();
    // how to store total nums to remember as gen days?
    // added: days_left column -> decrements using funcs
    let last_entry: Entry = Entry::get_last_row(conn).unwrap();
    let days_left: i32 = Entry::get_days_left(last_entry);
    let last_date: String = Entry::get_last_date(last_entry);
    let date: String = Values::gen_date();

    if date != last_date && days_left != 0 {
        let n = 0
        let days_left = days_left - n;
    }
}
*/

pub fn entry_sequence(conn: &Connection) {
    let total_rows: i64 = count_rows(conn).unwrap();

    match total_rows {
        // ─────────────────────────────────────────────
        // INITIAL STATE (no rows in DB)
        // ─────────────────────────────────────────────
        0 => {
            println!("\n### To Start your Brain Train ###");
            let total_days: i32 = get_user_input_total_days();

            let values = Values::gen_values();
            let entry = Entry {
                date: values.date,
                num: values.num,
                days_left: total_days,
            };

            Entry::insert_entry(entry, conn).unwrap();
        }

        // ─────────────────────────────────────────────
        // CONTINUATION STATE
        // ─────────────────────────────────────────────
        _ => {
            let diff: i32 = Entry::calculate_dates_difference(conn).unwrap();

            match diff {
                // ───── same day → do nothing
                d if d <= 0 => {
                    println!("\n### Entry already exists for today ###");
                    let last_row: Entry = Entry::get_last_row(conn).expect("[Error]: Cannot get last_row.");
                    println!("Last Row: {:?}\n", last_row);
                }

                // ───── exactly one day missing → add today
                1 => {
                    let values = Values::gen_values();
                    // Make sure that count doesn't drop below 1
                    let days_left = Entry::decrement_days_left(conn, 1).unwrap();

                    let entry = Entry {
                        date: values.date,
                        num: values.num,
                        days_left: days_left,
                    };

                    Entry::insert_entry(entry, conn).unwrap();
                }

                // ───── multiple days missing → backfill
                d if d > 1 => {
                    println!("\n### Backfilling {} missing days ###", d);

                    for offset in (1..=d).rev() {
                        let values = Values::gen_values_for_offset(offset);
                        // Make sure that count doesn't drop below 1
                        let days_left = Entry::decrement_days_left(conn, 1).unwrap();

                        let entry = Entry {
                            date: values.date,
                            num: values.num,
                            days_left: days_left,
                        };

                        Entry::insert_entry(entry, conn).unwrap();
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}

pub fn terminal(db_name: &str) {
    // Init: DB Sequence
    let conn = db_conn(db_name).unwrap();
    create_table_if_not_exists(db_name, &conn).unwrap();

    // Terminal logic:
    // - Starts at runtime
    // - uses command syntax ".cmd"
    // - loops for a single sequence of (cmd, processing, ouput)
    // - breaks loop for ".exit"
    loop {
        let usr_input = user_input();
        if usr_input.as_str().trim() == ".exit" {
            break
        } else {
            match usr_input.as_str().trim() {
                ".help" | "help" => { println!("{}", print_help_dialogue()); },
                ".exit" =>  println!(".exit"),
                ".num" => { print_num(Values::gen_num()); },
                ".date" => { print_date(Values::gen_date());}
                ".get" => { Entry::get_entry(get_user_input_date().trim(), &conn).unwrap(); },
                ".get_all" => { Entry::get_all_entries(&conn).unwrap(); },
                ".entry" => { entry_sequence(&conn); },
                _ => println!("User Input Empty"),
            }
        }
    }
}