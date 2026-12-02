use crate::day2::{Robot, challenge1::traverse};

pub fn optimal_path_distance(program: &str) -> usize {
    let rearranged = rearrange(program);

    traverse(&rearranged)
}

#[test]
fn test_optimal_path_distance() {
    assert!(optimal_path_distance("vrvbvg") == 33);
    assert!(optimal_path_distance("groovyyoyo") == 55);
    assert!(optimal_path_distance("roygbvroygbvroygbv") == 103);
}

fn rearrange(program: &str) -> String {
    let mut program = program.to_owned();

    let mut robot = Robot::new();
    let mut result = String::new();

    while program.len() > 0 {
        let mut deltas = to_deltas(&robot.0, &program).into_iter();
        let next = deltas.next().unwrap().0;
        result += next.to_string().as_str();

        robot.goto(&next);
        program = deltas
            .map(|(chr, _)| chr.to_string())
            .collect::<Vec<_>>()
            .join("");
    }

    dbg!(&result);

    result
}

#[test]
fn test_rearrange() {
    assert!(rearrange("vrvbvg") == "rvvvbg");
}

fn to_deltas(from: &char, program: &str) -> Vec<(char, usize)> {
    let mut deltas = program
        .chars()
        .map(|chr| (chr, Robot::delta(from, &chr)))
        .collect::<Vec<_>>();

    deltas.sort_by(|(_, a), (_, b)| b.cmp(a));

    deltas
}

#[test]
fn test_to_deltas() {
    assert!(
        to_deltas(&'r', "vrvbvg")
            == vec![('r', 6), ('v', 5), ('v', 5), ('v', 5), ('b', 4), ('g', 3),]
    );
}
