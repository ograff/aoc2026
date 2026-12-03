advent_of_code::solution!(2);

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(()),
        }
    }
}

impl Color {
    fn dist(&self, other: &Self) -> u8 {
        let me = *self as u8;
        let other = *other as u8;
        if other > me {
            other - me
        } else {
            Self::Violet as u8 - me + other + 1
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(part_one_helper(
        input.chars().map(|x| x.try_into().unwrap()),
    ))
}

fn part_one_helper(input: impl Iterator<Item = Color>) -> u64 {
    let mut pointer = Color::Red;
    let mut ret: u64 = 0;
    for c in input {
        ret += pointer.dist(&c) as u64;
        pointer = c
    }
    ret
}

pub fn part_two(input: &str) -> Option<u64> {
    #[cfg(true)]
    {
        use std::iter;

use Color::*;
        let desired_order = vec![Red, Violet, Blue, Green, Yellow, Orange];
        let mut map: [usize; Violet as usize + 1] = [0, 0, 0, 0, 0, 0];
        for color in input.chars().map(|x| Color::try_from(x).unwrap()) {
            map[color as usize] += 1;
        }
        let x= desired_order.iter().flat_map(|color| iter::repeat_n(color, map[*color as usize])).copied();
        Some(part_one_helper(x))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }
}
