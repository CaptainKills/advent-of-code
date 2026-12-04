use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn execute(input: &str) -> i32 {
    println!("Advent of Code: 'Foggy Forest' (Day 3)");

    execute_part1(input)
}

fn execute_part1(input: &str) -> i32 {
    let file = match File::open(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    let reader = BufReader::new(file);
    let mut map = Vec::new();

    for line in reader.lines() {
        let l = match line {
            Ok(l) => l,
            Err(e) => panic!("Could not read line! {e}"),
        };

        map.push(l);
    }

    let size = map[0].len();
    let mut count = 0;

    for i in 0..size {
        for j in 0..size {
            for distance in 1..size {
                if i + distance >= size || j + distance >= size {
                    continue;
                }

                let top_left = map[i].chars().nth(j).unwrap_or(' ');
                let top_right = map[i].chars().nth(j + distance).unwrap_or(' ');
                let bottom_left = map[i + distance].chars().nth(j).unwrap_or(' ');
                let bottom_right = map[i + distance].chars().nth(j + distance).unwrap_or(' ');

                if top_left == '#' && top_right == '#' && bottom_left == '#' && bottom_right == '#'
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn execute_part2(input: &str) -> i32 {
    let file = match File::open(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    let reader = BufReader::new(file);
    let mut map = Vec::new();

    for line in reader.lines() {
        let l = match line {
            Ok(l) => l,
            Err(e) => panic!("Could not read line! {e}"),
        };

        map.push(l);
    }

    let size = map[0].chars().count();
    let mut count = 0;

    for i in 0..size {
        for j in 0..size {
            for distance in 1..size {
                for rotation in 0..distance {
                    if i + distance >= size || j + distance >= size {
                        continue;
                    }

                    // Check Straight Squares
                    let top_left = map[i].chars().nth(j + rotation).unwrap_or(' ');
                    let top_right = map[i + rotation].chars().nth(j + distance).unwrap_or(' ');
                    let bottom_left = map[i + distance - rotation].chars().nth(j).unwrap_or(' ');
                    let bottom_right = map[i + distance]
                        .chars()
                        .nth(j + distance - rotation)
                        .unwrap_or(' ');

                    if top_left == '#'
                        && top_right == '#'
                        && bottom_left == '#'
                        && bottom_right == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

#[test]
fn test_part1() {
    let result = execute_part1("src/day_3/input_test_a1");
    assert_eq!(result, 1);

    let result = execute_part1("src/day_3/input_test_a2");
    assert_eq!(result, 1);

    let result = execute_part1("src/day_3/input_test_a3");
    assert_eq!(result, 1);

    let result = execute_part1("src/day_3/input_test_a4");
    assert_eq!(result, 1);

    let result = execute_part1("src/day_3/input_test_b1");
    assert_eq!(result, 2);

    let result = execute_part1("src/day_3/input_test_b2");
    assert_eq!(result, 2);

    let result = execute_part1("src/day_3/input_test_b3");
    assert_eq!(result, 2);

    let result = execute_part1("src/day_3/input_test_b4");
    assert_eq!(result, 2);

    let result = execute_part1("src/day_3/input_test_c1");
    assert_eq!(result, 5);

    let result = execute_part1("src/day_3/input_test_c2");
    assert_eq!(result, 30);
}

#[test]
fn test_part2() {
    let result = execute_part2("src/day_3/input_test_a1");
    assert_eq!(result, 1);
    let result = execute_part2("src/day_3/input_test_d1");
    assert_eq!(result, 1);
    let result = execute_part2("src/day_3/input_test_d2");
    assert_eq!(result, 1);
    let result = execute_part2("src/day_3/input_test_d3");
    assert_eq!(result, 1);

    let result = execute_part2("src/day_3/input_test_e1");
    assert_eq!(result, 6);
    let result = execute_part2("src/day_3/input_test_e2");
    assert_eq!(result, 6);

    let result = execute_part2("src/day_3/input_test_a4");
    assert_eq!(result, 5);
    let result = execute_part2("src/day_3/input_test_f1");
    assert_eq!(result, 196);
}
