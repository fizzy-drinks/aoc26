use std::{collections::HashMap, io};

use crate::shared::get_ids;

#[cfg(test)]
pub const TEST_FILE: &str = "test/day1.test.txt";

pub fn product_highest_ids(file: &str) -> io::Result<usize> {
    let id_counts = get_ids(file)?;
    let top_ids = highest(3, &id_counts);

    Ok(top_ids.iter().map(|id| *id).product())
}

#[test]
fn test_product_highest_ids() {
    let product = product_highest_ids(TEST_FILE).unwrap();

    dbg!(&product);

    assert!(product == 186276);
}

fn highest<'a>(n: usize, items: &'a HashMap<usize, usize>) -> Vec<&'a usize> {
    let mut top_n = vec![];
    let top_n_mut = &mut top_n;

    let mut entries = items.into_iter().collect::<Vec<_>>();
    entries.sort();

    entries.into_iter().for_each(|(id, value)| {
        if top_n_mut.len() < n {
            top_n_mut.push(id);
            return;
        }

        let top_values = top_n_mut.into_iter().map(|id| items.get(id).unwrap());
        for (i, top_value) in top_values.enumerate() {
            if value > top_value {
                top_n_mut.insert(i, id);

                if top_n_mut.len() > n {
                    top_n_mut.pop();
                }

                break;
            }
        }
    });

    top_n
}

#[test]
fn test_highest() {
    let id_counts = get_ids(TEST_FILE).unwrap();
    let highest = highest(3, &id_counts);

    dbg!(&highest);

    assert!(highest == vec![&57, &43, &76]);
}
