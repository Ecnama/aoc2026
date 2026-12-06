use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
    path::Path,
};

fn get_dists(input: &str) -> (HashMap<u64, [u64; 2]>, u64) {
    let graph: HashMap<u64, HashSet<u64>> = input.lines().fold(HashMap::new(), |mut acc, l| {
        let (node, neighbours) = l.split_once('-').unwrap();
        let from: u64 = node.parse().unwrap();
        neighbours.split(',').for_each(|s| {
            let to: u64 = s.parse().unwrap();
            acc.entry(from).or_default().insert(to);
            acc.entry(to).or_default().insert(from);
        });
        acc
    });
    let mut distances: HashMap<u64, [u64; 2]> = HashMap::new();
    let mut corners: Vec<u64> = graph
        .keys()
        .filter(|k| graph[*k].len() == 2)
        .copied()
        .collect();
    let corner: u64 = corners.remove(0);
    let mut queue: VecDeque<(u64, u64)> = VecDeque::from([(corner, 0)]);
    let mut seen: HashSet<u64> = HashSet::from([corner]);
    while let Some((node, dist)) = queue.pop_front() {
        distances.entry(node).or_default()[0] = dist;
        for next in &graph[&node] {
            if seen.insert(*next) {
                queue.push_back((*next, dist + 1));
            }
        }
    }
    let corner = *corners
        .iter()
        .min_by_key(|x| distances.get(*x).unwrap()[0])
        .unwrap();
    let mut queue: VecDeque<(u64, u64)> = VecDeque::from([(corner, 0)]);
    let mut seen: HashSet<u64> = HashSet::from([corner]);
    while let Some((node, dist)) = queue.pop_front() {
        distances.entry(node).or_default()[1] = dist;
        for next in &graph[&node] {
            if seen.insert(*next) {
                queue.push_back((*next, dist + 1));
            }
        }
    }
    let side = distances[&corner][0];
    (distances, side)
}

fn part1(input: &str) -> u64 {
    let (dists, side) = get_dists(input);
    *dists
        .iter()
        .find(|(_, v)| v[0] == side && v[1] == side)
        .unwrap()
        .0
}

fn part2(input: &str) -> String {
    let new_pos: [(i64, i64); 3] = [(47, 30), (29, 59), (56, 35)];
    let target: u64 = 2026;
    //let new_pos: [(u64, u64); 3] = [(11, 20), (10, 22), (12, 20)];
    //let target: u64 = 7;

    let (dists, side) = get_dists(input);
    let mut prev_pos: [(i64, i64); 3] = [(0, 0); 3];
    for i in 1..4u64 {
        let d0: u64 = dists[&i][0];
        let d1: u64 = dists[&i][1];
        prev_pos[i as usize - 1] = (((d0 + side - d1) / 2) as i64, ((d0 + d1 - side) / 2) as i64);
    }

    let target_pos: (i64, i64) = {
        let d0: u64 = dists[&target][0];
        let d1: u64 = dists[&target][1];
        (((d0 + side - d1) / 2) as i64, ((d0 + d1 - side) / 2) as i64)
    };

    let side = side as i64;
    let transform = |(x, y): (i64, i64), symmetry: usize| -> (i64, i64) {
        match symmetry {
            0 => (x, y),
            1 => (side - x, y),
            2 => (x, side - y),
            3 => (side - x, side - y),
            4 => (y, x),
            5 => (side - y, x),
            6 => (y, side - x),
            7 => (side - y, side - x),
            _ => unreachable!(),
        }
    };

    let symmetry = (0..8)
        .find(|&symmetry| {
            let (x0, y0) = transform(prev_pos[0], symmetry);
            let dx = new_pos[0].0 - x0;
            let dy = new_pos[0].1 - y0;

            (1..3).all(|i| {
                let (x, y) = transform(prev_pos[i], symmetry);
                (x + dx, y + dy) == new_pos[i]
            })
        })
        .expect("No valid symmetry found");

    let (x0, y0) = transform(prev_pos[0], symmetry);
    let (target_x, target_y) = transform(target_pos, symmetry);

    format!(
        "{},{}",
        target_x + new_pos[0].0 - x0,
        target_y + new_pos[0].1 - y0
    )
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: cargo run --bin <solution_bin_target> -- <input_file>")
    }

    let input: String = fs::read_to_string(Path::new(&args[1]))
        .expect(&format!("Couldn't read input file {}", args[1]));

    //let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
