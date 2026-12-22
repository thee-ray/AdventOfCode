use std::{fs, time::Instant};

fn main() {
  let input = fs::read_to_string("data/day08.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> String {
  let mut input = input.lines();
  let seed = input.next().unwrap().strip_prefix("Seed: ").unwrap();
  let password_start = input
    .next()
    .unwrap()
    .strip_prefix("Password start: ")
    .unwrap()
    .parse::<usize>()
    .unwrap()
    - 1;
  let password_length = input
    .next()
    .unwrap()
    .strip_prefix("Password length: ")
    .unwrap()
    .parse::<usize>()
    .unwrap();

  let c = find_char(seed, password_start);
  c.to_string();

  (password_start..password_start + password_length)
    .map(|i| find_char(seed, i))
    .collect::<String>()
}

fn part2(input: &str) -> String {
  let mut input = input.lines();
  let seed = input.next().unwrap().strip_prefix("Seed: ").unwrap();
  let password_start = input
    .next()
    .unwrap()
    .strip_prefix("Password start: ")
    .unwrap()
    .parse::<usize>()
    .unwrap()
    - 1
    + 100000000000000;
  let password_length = input
    .next()
    .unwrap()
    .strip_prefix("Password length: ")
    .unwrap()
    .parse::<usize>()
    .unwrap();

  let c = find_char(seed, password_start);
  c.to_string();

  (password_start..password_start + password_length)
    .map(|i| find_char(seed, i))
    .collect::<String>()
}

fn find_char(seed: &str, p: usize) -> char {
  if p < seed.len() {
    return seed.chars().nth(p).unwrap();
  }

  //n - bucket number
  let n = (8 * (p - seed.len()) + 1) as f64;
  let n = (n.sqrt() - 1.0) / 2.0;
  let n = n.floor() as usize;

  //k - position inside target bucket
  let k = p - seed.len() - (n * (n + 1)) / 2;

  //t - position from which p was copied
  let t = 2 * n - k;

  find_char(seed, t)
}
