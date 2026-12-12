use std::{env, fs, path::Path};

fn normalize_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut res: Vec<(i64, i64)> = Vec::new();
    ranges.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for (lo, hi) in ranges {
        if let Some(lst) = res.last_mut() {
            if lo <= lst.1 + 1 {
                lst.1 = lst.1.max(hi);
                continue;
            }
        }
        res.push((lo, hi));
    }
    res
}

fn range_inter(fst: &[(i64, i64)], snd: (i64, i64)) -> Vec<(i64, i64)> {
    fst.iter()
        .filter_map(|range| {
            let lo = range.0.max(snd.0);
            let hi = range.1.min(snd.1);
            (lo <= hi).then_some((lo, hi))
        })
        .collect()
}

fn part1(input: &str) -> i64 {
    input.lines().fold(2026, |acc, l| {
        let words: Vec<&str> = l.split_whitespace().collect();
        if words.contains(&">") && !(acc > words[8].parse::<i64>().unwrap()) {
            return acc;
        }
        if words.contains(&"<") && !(acc < words[8].parse::<i64>().unwrap()) {
            return acc;
        }
        if words[2] == "acc" {
            acc + words[4].parse::<i64>().unwrap()
        } else {
            words[2].parse::<i64>().unwrap() - acc
        }
    })
}

fn part2(input: &str) -> u64 {
    let mut poss: Vec<(i64, i64)> = vec![(2026, 2026)];
    for line in input.lines().rev() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let is_add = words[2] == "acc";
        let other = if is_add {
            words[4].parse::<i64>().unwrap()
        } else {
            words[2].parse::<i64>().unwrap()
        };
        let cond = match words.get(7) {
            Some(&">") => Some(('>', words[8].parse::<i64>().unwrap())),
            Some(&"<") => Some(('<', words[8].parse::<i64>().unwrap())),
            _ => None,
        };
        let inv: Vec<(i64, i64)> = poss
            .iter()
            .map(|(lo, hi)| {
                if is_add {
                    (lo - other, hi - other)
                } else {
                    (other - hi, other - lo)
                }
            })
            .collect();

        poss = if let Some((op, bound)) = cond {
            let (exc_min, exc_max, skp_min, skp_max) = match op {
                '>' => (bound + 1, i64::MAX, i64::MIN, bound),
                '<' => (i64::MIN, bound - 1, bound, i64::MAX),
                _ => unreachable!(),
            };
            let exc = range_inter(&inv, (exc_min, exc_max));
            let skp = range_inter(&poss, (skp_min, skp_max));
            normalize_ranges(exc.into_iter().chain(skp).collect())
        } else {
            normalize_ranges(inv)
        };
    }
    poss.iter().map(|&(lo, hi)| (hi - lo + 1) as u64).sum()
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
