use std::{collections::HashMap, fs};

const LETTER_ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn mapping(a: char) -> i32 {
    LETTER_ORDER
        .iter()
        .enumerate()
        .find(|(_, x)| **x == a)
        .unwrap_or((99, &'z'))
        .0
        .try_into()
        .unwrap()
}

fn distance(a: char, b: char) -> i32 {
    let mut distance = mapping(b) - mapping(a);
    if distance <= 0 {
        distance += LETTER_ORDER.len() as i32;
    }
    distance
}

pub fn solve_1() -> i32 {
            let input =
    fs::read_to_string("src/day2.txt")
                .unwrap()
                .chars()
        .collect::<Vec<_>>();
    ['r']
        .iter()
        .chain(
            input.iter()
        )
        .filter(|x| LETTER_ORDER.contains(x))
        .collect::<Vec<_>>()
        .windows(2)
        .map(|x| (x, distance(*x[0], *x[1])))
        //.inspect(|x| println!("{x:?}"))
        .map(|x| x.1)
        .sum()
}
