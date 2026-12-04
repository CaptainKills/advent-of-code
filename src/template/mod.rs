use std::fs::File;

pub fn execute(input: &str) -> i32 {
    println!("Advent of Code: '' (Day  )");

    execute_part1(input)
}

fn execute_part1(input: &str) -> i32 {
    let file = match File::open(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    0
}

fn execute_part2(input: &str) -> i32 {
    let file = match File::open(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    0
}

#[test]
fn test_part1() {
    let result = execute_part1("src/day_/input_test");
    assert_eq!(result, 0);
}

#[test]
fn test_part2() {
    let result = execute_part2("src/day_/input_test");
    assert_eq!(result, 0);
}
