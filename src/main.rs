use std::{collections::HashMap, fs::read_to_string, io};

const INPUT_FILE: &str = "data/day1.txt";

#[cfg(test)]
const TEST_FILE: &str = "test/day1.test.txt";

fn main() -> io::Result<()> {
    let result = product_highest_ids(INPUT_FILE)?;
    println!("1.1\t{result}");

    let result = product_lowest_ids(INPUT_FILE)?;
    println!("1.2\t{result}");

    Ok(())
}

fn product_highest_ids(file: &str) -> io::Result<usize> {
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

fn product_lowest_ids(file: &str) -> io::Result<usize> {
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

fn get_ids(file: &str) -> io::Result<HashMap<usize, usize>> {
    let contents = read_to_string(file)?;

    let mut id_counts = HashMap::new();
    contents.lines().for_each(|id| {
        let id = id.parse::<usize>().unwrap();

        let count = *id_counts.get(&id).unwrap_or(&0);

        id_counts.insert(id, count + 1);
    });

    Ok(id_counts)
}

#[test]
fn test_get_ids() {
    let id_counts = get_ids(TEST_FILE).unwrap();

    assert!(*id_counts.get(&57).unwrap() == 6);
    assert!(*id_counts.get(&76).unwrap() == 4);
    assert!(*id_counts.get(&43).unwrap() == 5);
    assert!(*id_counts.get(&55).unwrap() == 1);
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
