use sequence_it::{Values, db::Entry};

pub fn test_dates_conversions() {
    // Test string_to_naivedate and calculate_dates_difference_test
    let d1 = String::from("01-01-2025");
    //Values::string_to_naivedate(d1);
    let d2 = String::from("01-02-2025");

    let difference = Entry::calculate_dates_difference_test(d1.clone(), d2.clone());
    println!("Difference between {} and {} is {:?} days", d1.clone(), d2.clone(), difference);
}