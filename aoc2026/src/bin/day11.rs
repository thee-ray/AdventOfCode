use std::{fs, time::Instant};

fn main() {
  let input = fs::read_to_string("data/day11.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> i64 {
  input.lines().fold(2026_i64, |acc, line| {
    let line = &line[6..];
    let cleaned = line
      .replace("acc + ", "")
      .replace(" if acc <", "")
      .replace(" - acc", "")
      .replace(" if acc >", "");
    let mut splitted = cleaned.split(" ");
    let num = splitted.next().unwrap().parse::<i64>().unwrap();
    let new_acc = if line.contains("acc + ") {
      acc + num
    } else {
      num - acc
    };

    if line.contains("if acc <") {
      let num = splitted.next().unwrap().parse::<i64>().unwrap();
      if acc < num { new_acc } else { acc }
    } else if line.contains("if acc >") {
      let num = splitted.next().unwrap().parse::<i64>().unwrap();
      if acc > num { new_acc } else { acc }
    } else {
      new_acc
    }
  })
}

fn part2(input: &str) -> usize {
  let acc = input
    .lines()
    .rev()
    .fold(vec![(2026_i64, 2026_i64)], |acc, line| {
      let line = &line[6..];
      let cleaned = line
        .replace("acc + ", "")
        .replace(" if acc <", "")
        .replace(" - acc", "")
        .replace(" if acc >", "");
      let mut parts = cleaned.split(' ');
      let num: i64 = parts.next().unwrap().parse().unwrap();

      let adds = line.contains("acc + ");
      let new_acc: Vec<(i64, i64)> = acc
        .iter()
        .map(|&(lo, hi)| {
          if adds {
            (lo - num, hi - num)
          } else {
            (num - hi, num - lo)
          }
        })
        .collect();

      if line.contains("if acc <") {
        let limit: i64 = parts.next().unwrap().parse().unwrap();
        merge(
          clip(&new_acc, i64::MIN, limit - 1)
            .chain(clip(&acc, limit, i64::MAX))
            .collect(),
        )
      } else if line.contains("if acc >") {
        let limit: i64 = parts.next().unwrap().parse().unwrap();
        merge(
          clip(&new_acc, limit + 1, i64::MAX)
            .chain(clip(&acc, i64::MIN, limit))
            .collect(),
        )
      } else {
        merge(new_acc)
      }
    });

  acc.iter().map(|&(lo, hi)| (hi - lo + 1) as usize).sum()
}

fn merge(mut v: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
  v.sort();
  let mut out: Vec<(i64, i64)> = Vec::new();
  for (lo, hi) in v {
    match out.last_mut() {
      Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
      _ => out.push((lo, hi)),
    }
  }
  out
}

fn clip(ranges: &[(i64, i64)], lo: i64, hi: i64) -> impl Iterator<Item = (i64, i64)> + '_ {
  ranges
    .iter()
    .map(move |&(a, b)| (a.max(lo), b.min(hi)))
    .filter(|&(a, b)| a <= b)
}
