use std::{collections::HashMap, fs};

pub fn solve_1() -> i32 {
    fs::read_to_string("inputs/day1.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<i32>().expect("All lines should be numbers"))
        .fold(HashMap::new(), |mut acc: HashMap<i32, i32>, x| {
            let mut count = *acc.get(&x).unwrap_or(&0);
            count += 1;
            acc.insert(x, count);
            acc
        })
        .iter()
        .fold([(0, 0), (0, 0), (0, 0)], |mut acc, (x, count)| {
            if *count > acc[0].1 {
                acc[2] = acc[1];
                acc[1] = acc[0];
                acc[0] = (*x, *count);
            } else if *count > acc[1].1 {
                acc[2] = acc[1];
                acc[1] = (*x, *count);
            } else if *count > acc[2].1 {
                acc[2] = (*x, *count)
            };
            acc
        })
        .iter()
        .fold(1, |acc, x| acc * x.0)
}

pub fn solve_2() -> i32 {
    let mut list = fs::read_to_string("inputs/day1.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<i32>().expect("All lines should be numbers"))
        .fold(HashMap::new(), |mut acc: HashMap<i32, i32>, x| {
            let mut count = *acc.get(&x).unwrap_or(&0);
            count += 1;
            acc.insert(x, count);
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();
    list.sort_by_key(|a| a.1);
    list.iter().take(3).fold(1, |acc, e| acc * e.0)
}

// without hash map
#[allow(dead_code)]
pub fn solve_3() -> i32 {
    let mut list = fs::read_to_string("inputs/day1.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<i32>().expect("All lines should be numbers"))
        .collect::<Vec<_>>();
    list.sort();
    let mut list2 = list
        .chunk_by(|a, b| a == b)
        .map(|x| (x.first().expect("Will be at least one"), x.len()))
        .collect::<Vec<_>>();
    list2.sort_by_key(|a| a.1);
    list2.iter().take(3).fold(1, |acc, e| acc * e.0)
}
