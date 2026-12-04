use std::{env, fs, iter::repeat_n, path::Path};

fn get_least_instructions(input: &[u8]) -> u64 {
    let mut res = 0;
    for pattern_len in 1..(input.len() + 1) {
        let mut pattern: Vec<u8> = repeat_n(b'?', pattern_len).collect();
        let mut valid_len = true;
        for (i, c) in input.iter().enumerate() {
            if *c == b'?' {
                continue;
            }
            let pattern_idx = i % pattern_len;
            if pattern[pattern_idx] == b'?' || pattern[pattern_idx] == *c {
                pattern[pattern_idx] = *c;
            } else {
                valid_len = false;
                break;
            }
        }
        if valid_len {
            res += pattern.len() as u64;
            break;
        }
    }
    res
}

fn part1(input: &str) -> u64 {
    input.lines().fold(0, |acc, line| {
        acc + get_least_instructions(&line.bytes().collect::<Vec<u8>>())
    })
}

fn part2(input: &str) -> u64 {
    get_least_instructions(&input.lines().flat_map(|l| l.bytes()).collect::<Vec<u8>>())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input: String = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    //let input = "rgbrgbrgbr";

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
