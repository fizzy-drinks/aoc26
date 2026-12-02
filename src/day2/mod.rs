pub mod challenge1;
pub mod challenge2;

#[derive(Debug)]
pub struct Robot(char);

impl Robot {
    pub fn delta(a: &char, b: &char) -> usize {
        let mut robot = Self(*a);
        robot.goto(b)
    }

    pub fn new() -> Self {
        Self('r')
    }

    pub fn step(&self) -> Self {
        Self(match self {
            Robot('r') => 'o',
            Robot('o') => 'y',
            Robot('y') => 'g',
            Robot('g') => 'b',
            Robot('b') => 'v',
            Robot('v') => 'r',
            _ => panic!("Invalid step"),
        })
    }

    pub fn goto(&mut self, state: &char) -> usize {
        let mut i = 0;
        while self.0 != *state || i == 0 {
            *self = self.step();

            i += 1;
        }

        i
    }
}

#[test]
fn test_robot_goto() {
    let mut robot = Robot::new();
    assert!(robot.0 == 'r');
    assert!(robot.goto(&'r') == 6);
    assert!(robot.0 == 'r');
    assert!(robot.goto(&'o') == 1);
    assert!(robot.0 == 'o');
}
