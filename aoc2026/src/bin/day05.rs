use std::{collections::HashSet, fs, time::Instant};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day05.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> u64 {
  let buttons: Vec<Button> = input.trim().split(" ").map(parse).collect();
  let mut possibilities: HashSet<u64> = HashSet::new();

  for p in (0..3).map(|_| buttons.iter()).multi_cartesian_product() {
    let mut screen = Screen::new();
    for pp in p {
      screen.apply(pp);
    }
    possibilities.insert(screen.as_num());
  }

  possibilities.iter().sum::<u64>()
}

fn part2(input: &str) -> u64 {
  let buttons: Vec<Button> = input.trim().split(" ").map(parse).collect();
  let mut possibilities: HashSet<u64> = HashSet::new();
  let mut q: Vec<Screen> = vec![Screen::new()];

  while let Some(x) = q.pop() {
    for b in &buttons {
      let mut x = x.clone();
      x.apply(b);
      let state = x.as_num();
      if state < 10000 && !possibilities.contains(&state) {
        possibilities.insert(state);
        q.push(x);
      }
    }
  }

  possibilities.iter().sum::<u64>()
}

#[derive(Debug)]
enum Button {
  APPEND(u64),
  MULTIPLY(u64),
  DIVIDE(u64),
  REPLACE(u64, u64),
  OCT,
  BACKSPACE,
}

fn parse(x: &str) -> Button {
  let x = &x[1..x.len() - 1];
  if x == "bksp" {
    return Button::BACKSPACE;
  }
  if x == "oct" {
    return Button::OCT;
  }
  if x.contains("->") {
    let mut s = x.split("->");
    return Button::REPLACE(
      s.next().unwrap().parse::<u64>().unwrap(),
      s.next().unwrap().parse::<u64>().unwrap(),
    );
  }
  if x.starts_with("/") {
    return Button::DIVIDE(x[1..].parse::<u64>().unwrap());
  }
  if x.starts_with("*") {
    return Button::MULTIPLY(x[1..].parse::<u64>().unwrap());
  }
  Button::APPEND(x.parse::<u64>().unwrap())
}

#[derive(Debug, Clone)]
struct Screen(String);

impl Screen {
  fn new() -> Self {
    Screen("0".to_string())
  }
  fn as_num(&self) -> u64 {
    self.0.parse().unwrap()
  }
  fn is_empty(&self) -> bool {
    self.0 == "0"
  }
  fn apply(&mut self, btn: &Button) {
    match (self.is_empty(), btn) {
      (true, Button::APPEND(x)) => self.0 = x.to_string(),
      (false, Button::APPEND(x)) => self.0 += &x.to_string(),
      (_, Button::MULTIPLY(x)) => self.0 = (self.as_num() * x).to_string(),
      (_, Button::DIVIDE(x)) => self.0 = (self.as_num() / x).to_string(),
      (_, Button::REPLACE(x, y)) => self.0 = self.0.replace(&x.to_string(), &y.to_string()),
      (_, Button::OCT) => self.0 = format!("{:o}", self.as_num()),
      (_, Button::BACKSPACE) => {
        self.0 = self.0[0..self.0.len() - 1].to_string();
        if self.0 == "" {
          self.0 = "0".to_string();
        }
      }
    }
  }
}
