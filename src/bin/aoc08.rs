use std::{env, fs, path::Path};

fn sum_1_k(n: usize) -> usize {
    n * (n + 1) / 2
}

fn binary_search(target: usize, mut high: usize) -> usize {
    let mut low: usize = 1;
    while low < high {
        let mid: usize = low + (high - low) / 2;
        if sum_1_k(mid) >= target {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    high
}

fn find_pwd(seed: &[u8], pwd_start: usize, pwd_end: usize) -> String {
    let seed_end: usize = seed.len() - 1;
    let dist: usize = pwd_end - seed_end;
    let max_level: usize = {
        let mut bound = 1;
        while sum_1_k(bound) < dist {
            bound *= 2;
        }
        binary_search(dist, bound)
    };

    let mut pwd: String = String::with_capacity(pwd_end.saturating_sub(pwd_start));
    for mut idx in pwd_start..pwd_end {
        let mut level: usize = max_level;
        while idx > seed_end {
            let dist: usize = idx - seed_end;
            let new_level: usize = binary_search(dist, level);
            let rev: usize = sum_1_k(new_level) - dist;
            idx = new_level - 1 + rev;
            level = new_level;
        }
        pwd.push(seed[idx] as char);
    }
    pwd
}

fn part1(input: &str) -> String {
    let lines: Vec<&str> = input.split_whitespace().collect();
    let seed: Vec<u8> = lines[1].as_bytes().to_vec();
    let pwd_start: usize = lines[4].parse::<usize>().expect("Malformed input") - 1;
    let pwd_len: usize = lines[7].parse().expect("Malformed input");
    find_pwd(&seed, pwd_start, pwd_start + pwd_len)
}

fn part2(input: &str) -> String {
    let lines: Vec<&str> = input.split_whitespace().collect();
    let seed: Vec<u8> = lines[1].as_bytes().to_vec();
    let pwd_start: usize = lines[4].parse::<usize>().expect("Malformed input") + 99999999999999;
    let pwd_len: usize = lines[7].parse().expect("Malformed input");
    find_pwd(&seed, pwd_start, pwd_start + pwd_len)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input: String = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    //let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
