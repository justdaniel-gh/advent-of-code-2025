use nom::{
    IResult, Parser,
    character::{
        complete::{i32 as i32_parser, line_ending},
        one_of,
    },
    combinator::map,
    multi::separated_list1,
    sequence::pair,
};

enum Direction {
    Left,
    Right,
}

fn dir_num_pair(input: &str) -> IResult<&str, (Direction, i32)> {
    pair(
        map(one_of("LR"), |c| match c {
            'L' => Direction::Left,
            'R' => Direction::Right,
            _ => Direction::Left,
        }),
        i32_parser,
    )
    .parse(input)
}

fn parser(s: &str) -> IResult<&str, Vec<(Direction, i32)>> {
    separated_list1(line_ending, dir_num_pair).parse(s)
}

fn solve(rotations: &[(Direction, i32)]) -> i32 {
    // Dial starts at 50
    // Result is number of times it stops on 0

    let mut num_zeroes = 0;
    rotations.iter().fold(50, |pos, val| {
        let new_pos = match val.0 {
            Direction::Left => (pos - val.1).rem_euclid(100), // mod for negatives!
            Direction::Right => (pos + val.1) % 100,
        };
        if new_pos == 0 {
            num_zeroes += 1;
        }
        new_pos
    });

    num_zeroes
}

fn solve2(rotations: &[(Direction, i32)]) -> i32 {
    // Dial starts at 50
    // Result is number of times it stops or goes through 0

    let mut num_zeroes = 0;
    rotations.iter().fold(50, |pos, dir_amt| {
        let (zero_passes, new_pos) = match dir_amt.0 {
            Direction::Left => {
                // Negative - offset by 1 and shift to account for starting at 0
                let zeros = (pos - 1_i32).div_euclid(100) - (pos + -dir_amt.1 - 1).div_euclid(100);
                (zeros, (pos + -dir_amt.1).rem_euclid(100))
            }
            Direction::Right => {
                // positive
                let zeros = (pos + dir_amt.1).div_euclid(100);
                (zeros, (pos + dir_amt.1).rem_euclid(100))
            }
        };

        num_zeroes += zero_passes;
        new_pos
    });

    num_zeroes
}

fn main() {
    let rotations = utils::load_puzzle_data(1, parser);
    let password = solve(&rotations);
    println!("Solution 1: Actual Password: {}", password);

    let password = solve2(&rotations);
    println!("Solution 2: Actual Password: {}", password);
}

#[cfg(test)]
mod tests {
    use crate::{parser, solve, solve2};

    #[test]
    fn test_puzzle() {
        let test_data = utils::load_puzzle_test(1, 1, parser);
        let solution = solve(&test_data);
        assert_eq!(solution, 3);
    }

    #[test]
    fn test_puzzle2() {
        let test_data = utils::load_puzzle_test(1, 2, parser);
        let solution = solve2(&test_data);
        assert_eq!(solution, 6);
    }
}
