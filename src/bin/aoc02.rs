use std::{env, fs, path::Path};

fn part1(input: &str) -> u64 {
    let mut res: u64 = 0;
    let mut state: u64 = 0;
    input.trim().bytes().for_each(|c: u8| {
        let command: u64 = match c {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!("Unexpected command"),
        };
        res += if command <= state {
            6 + command - state
        } else {
            command - state
        };
        state = command;
    });
    res
}

fn part2(input: &str) -> u64 {
    let mut res: u64 = 0;
    let mut commands: [u16; 6] = [0; 6];
    input.trim().bytes().for_each(|c: u8| {
        commands[match c {
            b'r' => 0,
            b'v' => 1,
            b'b' => 2,
            b'g' => 3,
            b'y' => 4,
            b'o' => 5,
            _ => unreachable!("Unexpected command"),
        }] += 1;
    });
    let mut gap: u16 = 0;
    for n in commands {
        if n != 0 {
            res += (n * 6 - gap) as u64;
            gap = 1;
        } else {
            gap += 1;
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
