use rand::Rng;

pub fn gen_num() -> i32 {
    let mut rng = rand::rng();
    let num: i32 = rng.random_range(0..9);

    num
}

pub fn print_num(num: i32) {
    println!("{}", num);
}

pub fn gen_date() {

}

pub fn terminal() {
}