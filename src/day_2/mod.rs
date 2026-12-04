use std::collections::HashMap;
use std::fs;
use std::str;

const WAYPOINTS: &str = "roygbv";

pub fn execute(input: &str) -> usize {
    println!("Advent of Code: 'Fulminating Farmland' (Day 2)");

    execute_part1(input)
}

fn execute_part1(input: &str) -> usize {
    let route = match fs::read_to_string(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    let mut count: usize = 0;
    let mut new_index = 1;
    for (index, c) in route.trim().chars().enumerate() {
        print!("{c}: ");

        for i in 0..WAYPOINTS.len() {
            let position = (new_index + i) % WAYPOINTS.len();
            print!("({position}");

            let current_waypoint = match WAYPOINTS.chars().nth(position) {
                Some(wp) => wp,
                None => panic!("No char at {index}, {count}, {i}, {position}"),
            };
            print!(",{current_waypoint}) ");
            count += 1;

            if current_waypoint == c {
                println!("-> {count}");
                new_index = position + 1;
                break;
            }
        }
    }

    count
}

fn execute_part2(input: &str) -> usize {
    let route = match fs::read_to_string(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    let mut map: HashMap<char, i32> = HashMap::new();
    for c in route.trim().chars() {
        let value = match map.get(&c) {
            Some(val) => *val,
            None => 0,
        };

        map.insert(c, value + 1);
    }

    let mut route = String::new();
    for c in String::from("rvbgyo").chars() {
        let cnt = match map.get(&c) {
            Some(val) => *val,
            None => 0,
        };

        for _ in 0..cnt {
            route.push(c);
        }
    }

    let mut count: usize = 0;
    let mut new_index = 1;
    for (index, c) in route.trim().chars().enumerate() {
        print!("{c}: ");

        for i in 0..WAYPOINTS.len() {
            let position = (new_index + i) % WAYPOINTS.len();
            print!("({position}");

            let current_waypoint = match WAYPOINTS.chars().nth(position) {
                Some(wp) => wp,
                None => panic!("No char at {index}, {count}, {i}, {position}"),
            };
            print!(",{current_waypoint}) ");
            count += 1;

            if current_waypoint == c {
                println!("-> {count}");
                new_index = position + 1;
                break;
            }
        }
    }

    count
}

#[test]
fn test_part1() {
    let result = execute_part1("src/day_2/input_test_a1");
    assert_eq!(result, 16);

    let result = execute_part1("src/day_2/input_test_a2");
    assert_eq!(result, 11);

    let result = execute_part1("src/day_2/input_test_a3");
    assert_eq!(result, 30);

    let result = execute_part1("src/day_2/input_test_a4");
    assert_eq!(result, 35);
}

#[test]
fn test_part2() {
    let result = execute_part2("src/day_2/input_test_b1");
    assert_eq!(result, 32);

    let result = execute_part2("src/day_2/input_test_b2");
    assert_eq!(result, 33);

    let result = execute_part2("src/day_2/input_test_b3");
    assert_eq!(result, 55);

    let result = execute_part2("src/day_2/input_test_b4");
    assert_eq!(result, 103);
}
