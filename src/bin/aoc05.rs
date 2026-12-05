use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::Path,
};

enum Command {
    Apd(u64),
    Mul(u64),
    Div(u64),
    Swp(u64, u64),
    Oct(),
    Bsp(),
}

impl Command {
    fn apply(&self, x: u64) -> u64 {
        match &self {
            Command::Apd(n) => x * 10 + n,
            Command::Mul(n) => x * n,
            Command::Div(n) => x / n,
            Command::Swp(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Command::Oct() => format!("{x:o}").parse().unwrap(),
            Command::Bsp() => x / 10,
        }
    }
}

fn parse_cmds(input: &str) -> Vec<Command> {
    let mut cmds: Vec<Command> = Vec::new();
    let regex = Regex::new(
        r"\[(?:(?<apd>\d+)[^-])|(?:\*(?<mul>\d+))|(?:\/(?<div>\d+))|(?<swp>(\d+)->(\d+))|(?<oct>oct)|(?<bsp>bksp)\]",
    )
    .unwrap();
    for cap in regex.captures_iter(input) {
        for name in regex.capture_names().flatten() {
            if let Some(m) = cap.name(name) {
                match name {
                    "apd" => cmds.push(Command::Apd(m.as_str().parse().unwrap())),
                    "mul" => cmds.push(Command::Mul(m.as_str().parse().unwrap())),
                    "div" => cmds.push(Command::Div(m.as_str().parse().unwrap())),
                    "swp" => {
                        let (from, to) = m.as_str().split_once("->").unwrap();
                        cmds.push(Command::Swp(from.parse().unwrap(), to.parse().unwrap()));
                    }
                    "oct" => cmds.push(Command::Oct()),
                    "bsp" => cmds.push(Command::Bsp()),
                    _ => unreachable!(),
                }
            }
        }
    }
    cmds
}

fn part1_rec(value: u64, cmds: &Vec<Command>, seen: &mut HashMap<u64, u8>, left: u8) {
    if left == 0 {
        return;
    }
    for cmd in cmds {
        let next = cmd.apply(value);
        if !seen.contains_key(&next) || seen[&next] < left {
            seen.insert(next, left);
            part1_rec(next, cmds, seen, left - 1);
        }
    }
}

fn part2_rec(value: u64, cmds: &Vec<Command>, seen: &mut HashSet<u64>) {
    for cmd in cmds {
        let next = cmd.apply(value);
        if next > 9999 {
            continue;
        }
        if seen.insert(next) {
            part2_rec(next, cmds, seen);
        }
    }
}

fn part1(input: &str) -> u64 {
    let cmds: Vec<Command> = parse_cmds(input);
    let mut seen: HashMap<u64, u8> = HashMap::from([(0, 3)]);
    part1_rec(0, &cmds, &mut seen, 3);
    seen.keys().sum()
}

fn part2(input: &str) -> u64 {
    let cmds: Vec<Command> = parse_cmds(input);
    let mut seen: HashSet<u64> = HashSet::from([0]);
    part2_rec(0, &cmds, &mut seen);
    seen.iter().sum()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input: String = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    //let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
