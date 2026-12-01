use std::{collections::HashMap, io};

use crate::shared::get_ids;

#[cfg(test)]
pub const TEST_FILE: &str = "test/day1.test.txt";

pub fn product_lowest_ids(file: &str) -> io::Result<usize> {
    let id_counts = get_ids(file)?;
    let bottom_ids = lowest(3, &id_counts);

    Ok(bottom_ids.iter().map(|id| *id).product())
}

#[test]
fn test_product_lowest_ids() {
    let product = product_lowest_ids(TEST_FILE).unwrap();

    dbg!(&product);

    assert!(product == 193050);
}

fn lowest<'a>(n: usize, items: &'a HashMap<usize, usize>) -> Vec<&'a usize> {
    let mut bottom_n = vec![];
    let bottom_n_mut = &mut bottom_n;

    let mut entries = items.into_iter().collect::<Vec<_>>();
    entries.sort();
    entries.reverse();

    entries.into_iter().for_each(|(id, value)| {
        if bottom_n_mut.len() < n {
            bottom_n_mut.push(id);
            return;
        }

        let bottom_values = bottom_n_mut.into_iter().map(|id| items.get(id).unwrap());
        for (i, bottom_value) in bottom_values.enumerate() {
            if value < bottom_value {
                bottom_n_mut.insert(i, id);

                if bottom_n_mut.len() > n {
                    bottom_n_mut.pop();
                }

                break;
            }
        }
    });

    bottom_n
}

#[test]
fn test_lowest() {
    let id_counts: HashMap<usize, usize> = get_ids(TEST_FILE).unwrap();
    let lowest = lowest(3, &id_counts);

    dbg!(&lowest);

    assert!(lowest == vec![&55, &45, &78]);
}
