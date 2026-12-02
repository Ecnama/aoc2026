use std::{env, fs, path::Path};

fn part1(input: &str) -> u64 {
    let mut res = 0;
    let mut state = 0;
    input.trim().chars().for_each(|c| {
        let command = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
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
    let mut commands: [u16; 8] = [0; 8];
    input.trim().chars().for_each(|c| {
        commands[match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("Unexpected command"),
        }] += 1;
    });
    let mut state: usize = 0;
    let mut command: usize = 0;
    while commands.iter().any(|n| n != &0) {
        if commands[command] > 0 {
            commands[command] -= 1;
            res += if command <= state {
                (6 + command - state) as u64
            } else {
                (command - state) as u64
            };
            state = command;
        } else {
            command = (command + 5) % 6;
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
