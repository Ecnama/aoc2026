use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::Path,
};

use regex::Regex;

fn parse_cmds(input: &str) -> Vec<Box<dyn Fn(u64) -> u64 + '_>> {
    let mut cmds: Vec<Box<dyn Fn(u64) -> u64 + '_>> = Vec::new();
    Regex::new(r"\[(\d+)\]")
        .unwrap()
        .captures_iter(input)
        .map(|c| c.extract::<1>())
        .for_each(|(_, n)| {
            let apd: u64 = n[0].parse().unwrap();
            cmds.push(Box::new(move |x: u64| x * 10 + apd));
        });
    Regex::new(r"\[\*(\d+)\]")
        .unwrap()
        .captures_iter(input)
        .map(|c| c.extract::<1>())
        .for_each(|(_, n)| {
            let mul: u64 = n[0].parse().unwrap();
            cmds.push(Box::new(move |x: u64| x * mul));
        });
    Regex::new(r"\[\/(\d+)\]")
        .unwrap()
        .captures_iter(input)
        .map(|c| c.extract::<1>())
        .for_each(|(_, n)| {
            let div: u64 = n[0].parse().unwrap();
            cmds.push(Box::new(move |x: u64| x / div));
        });
    Regex::new(r"\[(\d+)\->(\d+)\]")
        .unwrap()
        .captures_iter(input)
        .map(|c| c.extract::<2>())
        .for_each(|(_, n)| {
            cmds.push(Box::new(move |x: u64| {
                x.to_string().replace(n[0], n[1]).parse().unwrap()
            }));
        });
    if input.contains("[oct]") {
        cmds.push(Box::new(move |x: u64| format!("{x:o}").parse().unwrap()))
    }
    if input.contains("[bksp]") {
        cmds.push(Box::new(move |x: u64| x / 10))
    }
    cmds
}

fn part1_rec(
    value: u64,
    cmds: &Vec<Box<dyn Fn(u64) -> u64 + '_>>,
    seen: &mut HashMap<u64, u8>,
    left: u8,
) {
    if left == 0 {
        return;
    }
    for cmd in cmds {
        let next = cmd(value);
        if !seen.contains_key(&next) || seen[&next] < left {
            seen.insert(next, left);
            part1_rec(next, cmds, seen, left - 1);
        }
    }
}

fn part2_rec(value: u64, cmds: &Vec<Box<dyn Fn(u64) -> u64 + '_>>, seen: &mut HashSet<u64>) {
    for cmd in cmds {
        let next = cmd(value);
        if next > 9999 {
            continue;
        }
        if seen.insert(next) {
            part2_rec(next, cmds, seen);
        }
    }
}

fn part1(input: &str) -> u64 {
    let cmds: Vec<Box<dyn Fn(u64) -> u64>> = parse_cmds(input);
    let mut seen: HashMap<u64, u8> = HashMap::from([(0, 3)]);
    part1_rec(0, &cmds, &mut seen, 3);
    seen.keys().sum()
}

fn part2(input: &str) -> u64 {
    let cmds: Vec<Box<dyn Fn(u64) -> u64>> = parse_cmds(input);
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
