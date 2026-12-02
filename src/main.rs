use std::{fs::read_to_string, io};

use crate::{
    challenge1_1::product_highest_ids, challenge1_2::product_lowest_ids, challenge2_1::traverse,
};

mod challenge1_1;
mod challenge1_2;
mod challenge2_1;
mod shared;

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

    Ok(())
}
