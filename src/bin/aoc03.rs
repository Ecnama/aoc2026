use std::{collections::BTreeSet, env, fs, path::Path};

fn get_trees_pos(input: &str) -> BTreeSet<usize> {
    input
        .lines()
        .collect::<Vec<&str>>()
        .concat()
        .chars()
        .enumerate()
        .fold(BTreeSet::new(), |mut acc, (i, c)| {
            if c == '#' {
                acc.insert(i);
            }
            acc
        })
}

fn part1(input: &str) -> u64 {
    let mut res: u64 = 0;
    let line_len: usize = input.find('\n').expect("No end of line found");
    let trees: BTreeSet<usize> = get_trees_pos(input);
    for top_left in trees.iter() {
        for top_right in trees.range((top_left + 1)..) {
            if top_right >= &(top_left / line_len * line_len + line_len) {
                break;
            }
            let side: usize = top_right - top_left;
            if trees.contains(&(top_left + line_len * side))
                && trees.contains(&(top_right + line_len * side))
            {
                res += 1
            }
        }
    }
    res
}

fn part2(input: &str) -> u64 {
    let mut res: u64 = 0;
    let line_len: usize = input.find('\n').expect("No end of line found");
    let trees: BTreeSet<usize> = get_trees_pos(input);
    for top_left in trees.iter() {
        for top_right in trees.range((top_left + 1)..) {
            if top_right.rem_euclid(line_len) <= top_left.rem_euclid(line_len) {
                continue;
            }
            let side: usize = top_right - top_left;
            if top_left.rem_euclid(line_len) as i32 - (side / line_len) as i32 >= 0
                && trees
                    .contains(&(top_left + side.rem_euclid(line_len) * line_len - side / line_len))
                && trees
                    .contains(&(top_right + side.rem_euclid(line_len) * line_len - side / line_len))
            {
                res += 1
            }
        }
    }
    res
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
