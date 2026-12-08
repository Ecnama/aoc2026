use std::{env, fs, path::Path};

fn find_pwd(seed: &[u8], pwd_start: usize, pwd_end: usize) -> String {
    let mut bound = seed.len() - 1;
    let mut n = 0;
    while bound < pwd_end {
        bound += n;
        n += 1;
    }
    (pwd_start..pwd_end).fold(String::new(), |mut acc, i| {
        let mut idx = i;
        let mut tmp_bound = bound;
        let mut tmp_n = n - 1;
        while idx > seed.len() - 1 {
            while tmp_bound - tmp_n >= idx {
                tmp_bound -= tmp_n;
                tmp_n -= 1;
            }
            idx = tmp_n - 1 + (tmp_bound - idx);
        }
        acc.push(seed[idx] as char);
        acc
    })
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
