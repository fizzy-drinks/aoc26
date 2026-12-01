use std::io;

use crate::{challenge1_1::product_highest_ids, challenge1_2::product_lowest_ids};

mod challenge1_1;
mod challenge1_2;
mod shared;

const INPUT_FILE: &str = "data/day1.txt";

fn main() -> io::Result<()> {
    let result = product_highest_ids(INPUT_FILE)?;
    println!("1.1\t{result}");

    let result = product_lowest_ids(INPUT_FILE)?;
    println!("1.2\t{result}");

    Ok(())
}
