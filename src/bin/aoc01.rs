use std::{cmp::Reverse, collections::HashMap, env, fs, path::Path};

fn part1(input: &str) -> u64 {
    let ids_freq: HashMap<&str, u32> = input.lines().fold(HashMap::new(), |mut acc, x| {
        *acc.entry(x).or_default() += 1;
        acc
    });

    let mut vec: Vec<(&str, u32)> = ids_freq.into_iter().collect();
    vec.sort_unstable_by_key(|&(_, freq)| Reverse(freq));
    vec[0..3]
        .iter()
        .map(|(id, _)| {
            id.parse::<u64>()
                .expect(format!("Failed to parse '{}'", id).as_str())
        })
        .product()
}

fn part2(input: &str) -> u64 {
    let ids_freq: HashMap<&str, u32> = input.lines().fold(HashMap::new(), |mut acc, x| {
        *acc.entry(x).or_default() += 1;
        acc
    });

    let mut vec: Vec<(&str, u32)> = ids_freq.into_iter().collect();
    vec.sort_unstable_by_key(|&(_, freq)| freq);
    vec[0..3]
        .iter()
        .map(|(id, _)| {
            id.parse::<u64>()
                .expect(format!("Failed to parse '{}'", id).as_str())
        })
        .product()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
