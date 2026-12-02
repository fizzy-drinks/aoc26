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

#[derive(Debug)]
struct Robot {
    pub state: char,
}

impl Robot {
    pub fn new() -> Self {
        Self { state: 'r' }
    }

    pub fn step(&mut self) -> () {
        self.state = match self.state {
            'r' => 'o',
            'o' => 'y',
            'y' => 'g',
            'g' => 'b',
            'b' => 'v',
            'v' => 'r',
            _ => panic!("Invalid step"),
        }
    }

    pub fn goto(&mut self, state: &char) -> usize {
        let mut i = 0;
        while self.state != *state || i == 0 {
            self.step();

            i += 1;
        }

        i
    }
}

#[test]
fn test_robot_goto() {
    let mut robot = Robot::new();
    assert!(robot.state == 'r');
    assert!(robot.goto(&'r') == 6);
    assert!(robot.state == 'r');
    assert!(robot.goto(&'o') == 1);
    assert!(robot.state == 'o');
}
