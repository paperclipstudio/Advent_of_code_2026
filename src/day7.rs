use regex::Regex;
use std::{collections::HashMap, fs};

pub fn part1() -> i32 {
    let input = fs::read_to_string("inputs/day7.txt").unwrap();
    let all_points: Vec<Unknown> = parse(&input);
    let mut done = HashMap::<&str, Point>::new();

    all_points.iter().for_each(|point| match point {
        Unknown::Raw(name, x, y) => {
            done.insert(name, Point::new(*x, *y));
        }
        Unknown::Between(_, _, _) => {}
        Unknown::Offset(_, _, _, _) => {}
    });
    all_points.iter().for_each(|point| match point {
        Unknown::Raw(name, x, y) => {
            done.insert(name, Point::new(*x, *y));
        }
        Unknown::Between(_, _, _) => {}
        Unknown::Offset(_, x, y, _) => {
            println!("{} {}", x, y);
        }
    });
    let mut count = 0;
    while count < 100 {
        count += 1;
        println!("Left {}", all_points.len() - done.len());
        all_points.iter().for_each(|x| match x {
            Unknown::Raw(_, _, _) => {}
            Unknown::Offset(name, x, y, from) => {
                if done.contains_key(from.as_str()) {
                    let first = done.get(from.as_str()).unwrap();
                    done.insert(
                        &name,
                        Point {
                            x: (first.x + x),
                            y: (first.y + y),
                        },
                    );
                } else if done.contains_key(name.as_str()) {
                    let first = done.get(name.as_str()).unwrap();
                    done.insert(
                        &from,
                        Point {
                            x: (first.x - x),
                            y: (first.y - y),
                        },
                    );
                }
            }
            Unknown::Between(name, a, b) => {
                if done.contains_key(a.as_str()) && done.contains_key(b.as_str()) {
                    let first = done.get(a.as_str()).unwrap();
                    let secon = done.get(b.as_str()).unwrap();
                    done.insert(
                        &name,
                        Point {
                            x: (first.x + secon.x) / 2,
                            y: (first.y + secon.y) / 2,
                        },
                    );
                } else if done.contains_key(name.as_str()) && done.contains_key(b.as_str()) {
                    let first = done.get(name.as_str()).unwrap();
                    let secon = done.get(b.as_str()).unwrap();
                    let new = Point {
                        x: (first.x * 2 - secon.x),
                        y: (first.y * 2 - secon.y),
                    };
                    if done.contains_key(a.as_str()) {
                        //                      dbg!(done.get(a.as_str()).unwrap());
                        //                     dbg!(&new);

                        assert!(new == *done.get(a.as_str()).unwrap());
                    }

                    done.insert(&a, new);
                } else if done.contains_key(name.as_str()) && done.contains_key(a.as_str()) {
                    let first = done.get(name.as_str()).unwrap();
                    let secon = done.get(a.as_str()).unwrap();

                    let new = Point {
                        x: (first.x * 2 - secon.x),
                        y: (first.y * 2 - secon.y),
                    };
                    if done.contains_key(b.as_str()) {
                        //                        dbg!(done.get(b.as_str()).unwrap());
                        //                       dbg!(&new);

                        assert!(new == *done.get(b.as_str()).unwrap());
                    }

                    done.insert(&b, new);
                }
            }
        });
        if done.contains_key("SHOVEL") {
            println!("done {:?}", done.get("SHOVEL").unwrap())
        }
        if done.contains_key("X") {
            println!("done part2 {:?}", done.get("X").unwrap())
        }
    }

    println!("SHOVEL is between VN and PCN");
    println!(
        "{:?} is between {:?} and {:?}",
        done["SHOVEL"], done["VN"], done["PCN"]
    );

    //VN is between JBPKJR and CD
    //PCN is between DPR and GW
    (all_points.len() - done.len()) as i32
}

pub fn part2() -> i32 {
    0
}

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }
}

enum Point2 {
    Solid(i32, i32),
    Loose(i32, i32),
}

#[derive(Clone)]
enum Unknown {
    Raw(String, i32, i32),
    Between(String, String, String),
    Offset(String, i32, i32, String),
}

fn parse(input: &str) -> Vec<Unknown> {
    let raw = Regex::new(r"^(.*) is at (.*),(.*)$").expect("VALID");
    let between = Regex::new(r"^(.*) is between (.*) and (.*)$").expect("VALID");
    let offset = Regex::new(r"^(.*) is \+?(-?.*),\+?(-?\d*) from (.*)$").expect("VALID");

    input
        .lines()
        .map(|line| {
            if let Some(cap) = raw.captures(line) {
                Unknown::Raw(
                    cap.get(1).unwrap().as_str().to_string(),
                    cap.get(2).unwrap().as_str().parse().unwrap(),
                    cap.get(3).unwrap().as_str().parse().unwrap(),
                )
            } else if let Some(cap) = between.captures(line) {
                Unknown::Between(
                    cap.get(1).unwrap().as_str().to_string(),
                    cap.get(2).unwrap().as_str().to_string(),
                    cap.get(3).unwrap().as_str().to_string(),
                )
            } else if let Some(cap) = offset.captures(line) {
                Unknown::Offset(
                    cap.get(1).unwrap().as_str().to_string(),
                    cap.get(2).unwrap().as_str().parse().unwrap(),
                    cap.get(3).unwrap().as_str().parse().unwrap(),
                    cap.get(4).unwrap().as_str().to_string(),
                )
            } else {
                panic!("Issue with {}", line);
            }
        })
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn name() {
        let input = "TWVW is at 12396,15670
JQFWQB is at 12650,10700
TS is between MTCC and BJ
JWS is between PGMSJN and CSKMM
FMB is at 12369,16581
HGGDVW is +19,-384 from FPHVKR
NNNBJ is between SDQ and CN";
        assert!(!parse(input).is_empty());
    }
}
