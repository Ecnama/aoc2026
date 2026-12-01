use std::{collections::HashMap, env, fs, path::Path};

fn get_id_freqs(input: &str) -> Vec<(u32, u32)> {
    input
        .lines()
        .fold(HashMap::new(), |mut acc, id| {
            *acc.entry(
                id.parse()
                    .expect(format!("Failed to parse '{}'", id).as_str()),
            )
            .or_default() += 1;
            acc
        })
        .into_iter()
        .collect()
}

fn part1(input: &str) -> u64 {
    let mut id_freqs: Vec<(u32, u32)> = get_id_freqs(input);
    let n: usize = id_freqs.len() - 4;
    id_freqs
        .select_nth_unstable_by_key(n, |&(_, freq)| freq)
        .2
        .iter()
        .map(|&(id, _)| id as u64)
        .product()
}

fn part2(input: &str) -> u64 {
    let mut id_freqs: Vec<(u32, u32)> = get_id_freqs(input);
    id_freqs
        .select_nth_unstable_by_key(3, |&(_, freq)| freq)
        .0
        .iter()
        .map(|&(id, _)| id as u64)
        .product()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input: String = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
