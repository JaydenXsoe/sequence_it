pub mod db;
use rand::Rng;
use chrono::offset::Local;
use std::io::{self, Write};

#[derive(Debug)]
pub struct Values {
    num: i32,
    date: String,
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

        // Format the date using the desired specifier
        let dmy_date = format!("{}", date.format("%d-%m-%y"));
        //println!("Formatted date (dd-mm-yy): {}", formatted_date);

        //println!("{}", dmy_date);
        dmy_date
    }
    
    pub fn gen_values() -> (i32, String) {
        let num = Values::gen_num();
        let date = Values::gen_date();
        (num, date)
    }
}


pub fn print_num(num: i32) {
    print!("[sequence_it]> ");
    io::stdout().flush().expect("Failed to flush stdout");
    println!("{}", num);
}

pub fn print_values(values: (i32, String)) {
    print!("[sequence_it]> ");
    io::stdout().flush().expect("Failed to flush stdout");
    println!("Number: {}, Date: {}", values.0, values.1);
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
        .num = generate random number
        .entry = generate entry;";
    
    help_dialogue.to_string()
}

pub fn match_funcs(usr_input: String) {
    match usr_input.as_str().trim() {
        ".help" | "help" => { println!("{}", print_help_dialogue()); },
        ".exit" =>  println!(".exit"),
        ".num" => { print_num(Values::gen_num()); },
        ".entry" => { print_values(Values::gen_values()); },
        _ => println!("User Input Empty"),
    }
}

pub fn terminal() {

    // Terminal logic:
    // - Starts at runtime
    // - uses command syntax ".CMD"
    // - loops for a single sequence of (cmd, processing, ouput)
    // - breaks loop for ".exit"

    loop {
        let usr_input = user_input();
        if usr_input.as_str().trim() == ".exit" {
            break
        } else {
            match_funcs(usr_input.clone());
        }
    }
}