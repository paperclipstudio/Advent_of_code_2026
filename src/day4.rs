use std::fs;

pub fn part1() -> u32 {
    // 309 too low
    let input = fs::read_to_string("inputs/day4.txt").unwrap();
    input.lines().map(smallest).sum()
}

pub fn part2() -> u32 {
    let input = fs::read_to_string("inputs/day4.txt").unwrap();
    smallest(&input)
}

const _LETTER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn smallest(input: &str) -> u32 {
    println!("input {input}");
    let list = input.chars().filter(|c| *c != '\n').collect::<Vec<_>>();
    let t = (1..input.len() + 1)
        .map(|window_size| {
            let mut acc = vec![];
            acc.resize(window_size, '?');
            list.chunks(window_size)
                //                .inspect(|x| println!("=={:?}", x))
                .fold(acc.clone(), |mut acc, x| {
                    acc.iter_mut().zip(x.iter()).for_each(|(a, b)| {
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
                    });

                    //                    println!("{:?}", acc);
                    acc
                })
        })
        .skip_while(|xs| xs.iter().any(|x| *x == 'x'))
        .next();
    t.unwrap().len() as u32
}

#[cfg(test)]
mod test {
    use super::smallest;
    const SAMPLES: [&str; 6] = [
        "rgbrgbrgbr", // rgb
        "?rv",        // vr
        "o??v???y",   //
        "??bg?v??",
        "??b?????", // b
        "???",      // r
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

    #[test]
    fn panic_input() {
        assert_eq!(8, smallest("gyg?r??o"));
    }
    #[test]
    fn name() {
        let part_2 = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(16, smallest(part_2));
    }
}
