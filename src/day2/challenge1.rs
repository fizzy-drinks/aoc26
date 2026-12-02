use crate::day2::Robot;

pub fn traverse(program: &str) -> usize {
    let mut robot = Robot::new();

    let mut traversed = 0;
    for chr in program.chars() {
        traversed += robot.goto(&chr);
    }

    traversed
}

#[test]
fn test_traverse() {
    assert!(traverse("roygbv") == 11);
    assert!(traverse("vbgyor") == 30);
    assert!(traverse("vvvvvv") == 35);
}
