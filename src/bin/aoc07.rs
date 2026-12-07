use std::{collections::HashMap, env, fs, path::Path};

use z3::{Solver, ast::Real};

#[derive(Debug)]
enum Rule<'a> {
    At(i64, i64),
    From(&'a str, i64, i64),
    Between(&'a str, &'a str),
}

fn part1_rec(infos: &HashMap<&str, Rule>, loc: &str) -> (i64, i64) {
    match infos.get(loc) {
        Some(Rule::At(x, y)) => (*x, *y),
        Some(Rule::Between(a, b)) => {
            let a_pos: (i64, i64) = part1_rec(infos, a);
            let b_pos: (i64, i64) = part1_rec(infos, b);
            ((a_pos.0 + b_pos.0) / 2, (a_pos.1 + b_pos.1) / 2)
        }
        Some(Rule::From(other, dx, dy)) => {
            let other_pos: (i64, i64) = part1_rec(infos, other);
            (other_pos.0 + dx, other_pos.1 + dy)
        }
        _ => unreachable!(),
    }
}

fn ensure_const<'a>(consts: &mut HashMap<&'a str, (Real, Real)>, name: &'a str) {
    consts.entry(name).or_insert_with(|| {
        (
            Real::fresh_const(&format!("{name}_x")),
            Real::fresh_const(&format!("{name}_y")),
        )
    });
}

fn part1(input: &str) -> String {
    let infos: HashMap<&str, Rule<'_>> = input.lines().fold(
        HashMap::new(),
        |mut acc: HashMap<&str, Rule<'_>>, l: &str| {
            let words: Vec<&str> = l.split_whitespace().collect();
            match words[2] {
                "at" => {
                    let (x, y) = words[3].split_once(',').expect("Malformed input");
                    acc.insert(
                        words[0],
                        Rule::At(
                            x.parse().expect("Malformed input"),
                            y.parse().expect("Malformed input"),
                        ),
                    );
                }
                "between" => {
                    acc.insert(words[0], Rule::Between(words[3], words[5]));
                }
                _ => {
                    let (dx, dy) = words[2].split_once(',').expect("Malformed input");
                    acc.insert(
                        words[0],
                        Rule::From(
                            words[4],
                            dx.parse().expect("Malformed input"),
                            dy.parse().expect("Malformed input"),
                        ),
                    );
                }
            }
            acc
        },
    );
    let shovel_pos: (i64, i64) = part1_rec(&infos, "SHOVEL");
    format!("{},{}", shovel_pos.0, shovel_pos.1)
}

fn part2(input: &str) -> String {
    let solver: Solver = Solver::new();
    let mut consts: HashMap<&str, (Real, Real)> = HashMap::new();
    input.lines().for_each(|l: &str| {
        let words: Vec<&str> = l.split_whitespace().collect();
        let location = words[0];
        ensure_const(&mut consts, location);
        match words[2] {
            "at" => {
                let (x, y) = words[3].split_once(',').expect("Malformed input");
                solver.assert(
                    consts[location]
                        .0
                        .eq(Real::from_rational(x.parse().expect("Malformed input"), 1)),
                );
                solver.assert(
                    consts[location]
                        .1
                        .eq(Real::from_rational(y.parse().expect("Malformed input"), 1)),
                );
            }
            "between" => {
                let (a, b) = (words[3], words[5]);
                ensure_const(&mut consts, a);
                ensure_const(&mut consts, b);
                solver.assert(
                    consts[location]
                        .0
                        .eq((&consts[a].0 + &consts[b].0) / Real::from_rational(2, 1)),
                );
                solver.assert(
                    consts[location]
                        .1
                        .eq((&consts[a].1 + &consts[b].1) / Real::from_rational(2, 1)),
                );
            }
            _ => {
                let other = words[4];
                ensure_const(&mut consts, other);
                let (dx, dy) = words[2].split_once(',').expect("Malformed input");
                solver
                    .assert(consts[location].0.eq(&consts[other].0
                        + Real::from_rational(dx.parse().expect("Malformed input"), 1)));
                solver
                    .assert(consts[location].1.eq(&consts[other].1
                        + Real::from_rational(dy.parse().expect("Malformed input"), 1)));
            }
        }
    });
    for solution in solver
        .solutions([&consts["X"].0, &consts["X"].1], true)
        .take(1)
    {
        return format!("{},{}", solution[0].approx(0), solution[1].approx(0));
    }
    String::from("No solution found")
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
