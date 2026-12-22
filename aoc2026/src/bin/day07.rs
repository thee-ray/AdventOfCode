use std::{
  collections::{HashMap, HashSet},
  fs,
  time::Instant,
};

use nalgebra::{DMatrix, DVector};

fn main() {
  let input = fs::read_to_string("data/day07.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {},{}", part1_ans.0, part1_ans.1);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {},{}", part2_ans.0, part2_ans.1);
}

fn part1(input: &str) -> (i64, i64) {
  solve(input, "SHOVEL")
}

fn part2(input: &str) -> (i64, i64) {
  solve(input, "X")
}

fn solve(input: &str, target: &str) -> (i64, i64) {
  let mut known: HashMap<String, Point> = HashMap::new();
  let mut relatives: Vec<Relative> = Vec::new();
  let mut betweens: Vec<Between> = Vec::new();

  for line in input.lines() {
    if line.contains("is at") {
      let (k, v) = parse_known(line);
      known.insert(k, v);
    }
    if line.contains("from") {
      let rel = parse_relative(line);
      relatives.push(rel);
    }
    if line.contains("between") {
      let bet = parse_between(line);
      betweens.push(bet);
    }
  }

  let mut keys = HashSet::<String>::new();
  for (k, _) in &known {
    keys.insert(k.clone());
  }
  for r in &relatives {
    keys.insert(r.0.clone());
    keys.insert(r.2.clone());
  }
  for b in &betweens {
    keys.insert(b.0.clone());
    keys.insert(b.1.clone());
    keys.insert(b.2.clone());
  }
  let keys = keys
    .into_iter()
    .enumerate()
    .map(|(i, k)| (k, i))
    .collect::<HashMap<String, usize>>();

  let mut a = DMatrix::zeros(keys.len(), keys.len());
  let mut bx = DVector::zeros(keys.len());
  let mut by = DVector::zeros(keys.len());

  let mut row = 0;
  for (k, (x, y)) in &known {
    a[(row, keys.get(k).unwrap().clone())] = 1.0;
    bx[row] = *x as f64;
    by[row] = *y as f64;
    row += 1;
  }
  for (start, (x, y), end) in &relatives {
    a[(row, keys.get(start).unwrap().clone())] = 1.0;
    a[(row, keys.get(end).unwrap().clone())] = -1.0;
    bx[row] = *x as f64;
    by[row] = *y as f64;
    row += 1;
  }
  for (start, mid, end) in &betweens {
    a[(row, keys.get(start).unwrap().clone())] = -1.0;
    a[(row, keys.get(end).unwrap().clone())] = -1.0;
    a[(row, keys.get(mid).unwrap().clone())] = 2.0;
    row += 1;
  }

  let svd = a.svd(true, true);
  let x = svd.solve(&bx, 1e-9).unwrap();
  let y = svd.solve(&by, 1e-9).unwrap();

  (
    x[*keys.get(target).unwrap()].round() as i64,
    y[*keys.get(target).unwrap()].round() as i64,
  )
}

type Point = (i64, i64);
type Relative = (String, Point, String);
type Between = (String, String, String);

fn parse_known(input: &str) -> (String, Point) {
  let input = input.replace(" is at ", ",");
  let mut input = input.split(",");
  let id = input.next().unwrap().to_string();
  let p = (
    input.next().unwrap().parse().unwrap(),
    input.next().unwrap().parse().unwrap(),
  );
  (id, p)
}

fn parse_relative(input: &str) -> Relative {
  let input = input.replace(" is ", ",").replace(" from ", ",");
  let mut input = input.split(",");
  let start = input.next().unwrap().to_string();
  let p = (
    input.next().unwrap().parse().unwrap(),
    input.next().unwrap().parse().unwrap(),
  );
  let end = input.next().unwrap().to_string();
  (start, p, end)
}

fn parse_between(input: &str) -> Between {
  let input = input.replace(" is between ", ",").replace(" and ", ",");
  let mut input = input.split(",");
  let mid = input.next().unwrap().to_string();
  let start = input.next().unwrap().to_string();
  let end = input.next().unwrap().to_string();
  (start, mid, end)
}
