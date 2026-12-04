use core::panic;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str;

pub fn execute(input: &str) -> i32 {
    println!("Advent of Code: 'Dusty Shed' (Day 1)");

    execute_part1(input)
}

fn execute_part1(input: &str) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();

    let file = match File::open(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    let reader = BufReader::new(file);

    for line in reader.lines() {
        let l = match line {
            Ok(l) => l,
            Err(e) => panic!("Unable to parse line: {e}"),
        };

        let num: i32 = match l.parse() {
            Ok(num) => num,
            Err(e) => panic!("NaN: {e}"),
        };

        let count = match map.get(&num) {
            Some(c) => *c,
            None => 0,
        };

        map.insert(num, count + 1);
    }
    let mut count_vec: Vec<(&i32, &i32)> = map.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    count_vec[0].0 * count_vec[1].0 * count_vec[2].0
}

fn execute_part2(input: &str) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::new();

    let file = match File::open(input) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open file: {e}"),
    };

    let reader = BufReader::new(file);

    for line in reader.lines() {
        let l = match line {
            Ok(l) => l,
            Err(e) => panic!("Unable to parse line: {e}"),
        };

        let num: i32 = match l.parse() {
            Ok(num) => num,
            Err(e) => panic!("NaN: {e}"),
        };

        let count = match map.get(&num) {
            Some(c) => *c,
            None => 0,
        };

        map.insert(num, count + 1);
    }
    let mut count_vec: Vec<(&i32, &i32)> = map.iter().collect();
    count_vec.sort_by(|a, b| a.1.cmp(b.1));

    count_vec[0].0 * count_vec[1].0 * count_vec[2].0
}

#[test]
fn test_part1() {
    let result = execute_part1("src/day_1/input_test");
    assert_eq!(result, 186276);
}

#[test]
fn test_part2() {
    let result = execute_part2("src/day_1/input_test");
    assert_eq!(result, 193050);
}
