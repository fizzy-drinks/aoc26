use std::{fs::read_to_string, io};

use crate::{
    day1::{challenge1::product_highest_ids, challenge2::product_lowest_ids},
    day2::{challenge1::traverse, challenge2::optimal_path_distance},
};

mod day1;
mod day2;

const DAY1: &str = "data/day1.txt";
const DAY2: &str = "data/day2.txt";

fn main() -> io::Result<()> {
    let result = product_highest_ids(DAY1)?;
    println!("1.1\t{result}");

    let result = product_lowest_ids(DAY1)?;
    println!("1.2\t{result}");

    let day2 = read_to_string(DAY2)?;
    let result = traverse(&day2);
    println!("2.1\t{result}");

    let result = optimal_path_distance(&day2);
    println!("2.2\t{result}");

    Ok(())
}
