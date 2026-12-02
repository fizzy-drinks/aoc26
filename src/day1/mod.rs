use std::{collections::HashMap, fs::read_to_string, io};

pub mod challenge1;
pub mod challenge2;

#[cfg(test)]
pub const TEST_FILE: &str = "test/day1.test.txt";

pub fn get_ids(file: &str) -> io::Result<HashMap<usize, usize>> {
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

    dbg!(&id_counts);

    assert!(*id_counts.get(&57).unwrap() == 6);
    assert!(*id_counts.get(&76).unwrap() == 4);
    assert!(*id_counts.get(&43).unwrap() == 5);
    assert!(*id_counts.get(&55).unwrap() == 1);
}
