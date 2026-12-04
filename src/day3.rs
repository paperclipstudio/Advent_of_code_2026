use std::fs;

pub fn part1() -> u32 {
    let _input = fs::read_to_string("src/day3.txt").unwrap();
    0
}

pub fn part2() -> u32 {
    0
}

const LETTER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn smallest(input: &str) -> u32 {
    let list = input
        .chars()
        .cycle()
        .take(input.len() * 2)
        .collect::<Vec<_>>();
    let t = (0..input.len())
        .map(|window_size| {
            let mut acc = vec![];
            acc.resize(window_size, '?');
            list.windows(window_size)
                .try_fold(acc, |mut acc: Vec<char>, x: &[char]| {
                    assert_eq!(acc.len(), x.len());
                    acc
                        .iter_mut()
                        .zip(x.iter())
                        .map(|(a, b)| {
                            let current = *a;

                            match (current, b) {
                                ('?', '?') => {}
                                (_, '?') => {}
                                ('?', b) => {
                                    *a = *b;
                                }
                                _ => {
                                    if current == *b {
                                    } else {
                                        *a = 'x';
                                    }
                                }
                            }
                        })
                    if acc.iter().all(|x| *x != 'x') {
                        Some(acc)
                    } else {
                        None
                    }
                });
        })
        .collect::<Vec<_>>();
    println!("{:?}", t);
    3
}

#[cfg(test)]
mod test {
    use super::smallest;
    const SAMPLES: [&str; 6] = [
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
    ];

    const LENS: [u32; 6] = [3, 2, 5, 4, 1, 1];

    #[test]
    fn one1() {
        SAMPLES
            .iter()
            .zip(LENS.iter())
            .enumerate()
            .for_each(|(i, (string, len))| {
                assert_eq!(smallest(string), *len, "Sample {} {}", i, SAMPLES[i])
            })
    }
}
