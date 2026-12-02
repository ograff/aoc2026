use std::{collections::HashMap, string::FromUtf16Error};

advent_of_code::solution!(1);

fn convert(input: &str) -> Vec<u64> {
    input.lines().map(|x| x.parse().unwrap()).collect()
}

fn freq(input: Vec<u64>) -> HashMap<u64, usize> {
    let mut ret = HashMap::new();
    for x in input {
        if !ret.contains_key(&x) {
            ret.insert(x, 0);
        }
        *ret.get_mut(&x).unwrap() += 1;
    }
    ret
}

fn list_by_freqs(input: &str) -> Vec<u64> {
    let nums = convert(input);
    let mut freqs: Vec<(u64, usize)> = freq(nums).into_iter().collect();
    freqs.sort_unstable_by_key(|x| x.1);
    let freq_sorted_ids: Vec<u64> = freqs.into_iter().map(|x| x.0).collect();
    freq_sorted_ids
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut list = list_by_freqs(input);
    list.reverse();
    let x: u64 = list[..3].iter().map(|x| dbg!(x)).product();
    Some(x)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut list = list_by_freqs(input);
    let x: u64 = list[..3].iter().map(|x| dbg!(x)).product();
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
