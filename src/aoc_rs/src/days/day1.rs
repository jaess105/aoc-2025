use crate::aoc::aoc_day::AocDayData;

pub fn day1() -> AocDayData {
    AocDayData::new(1, "resources/day01".to_string(), solve_a, solve_b)
}

enum Direction {
    R(i64),
    L(i64),
}

fn solve_a(input: &str) -> i64 {
    let directions = extract_rotations(input);

    let (_, z_count) = directions
        .iter()
        .fold((50_i64, 0_i64), |(dial, z_count), dir| {
            let res = match dir {
                Direction::L(num) => dial - num,
                Direction::R(num) => dial + num,
            } % 100;

            (res, z_count + if res == 0 { 1 } else { 0 })
        });

    z_count
}

fn solve_b(input: &str) -> i64 {
    let directions = extract_rotations(input);

    let (_, z_count) = directions
        .iter()
        .fold((50_i64, 0_i64), |(dial, z_count), dir| {
            let (cnt, distance_to_zero, dir_cnt) = match dir {
                Direction::L(num) => (*num, dial, -*num),
                Direction::R(num) => (*num, 100 - dial, *num),
            };

            let acc = (dial + dir_cnt) % 100;

            (
                if acc < 0 { acc + 100 } else { acc },
                z_count
                    + (cnt - distance_to_zero) / 100
                    + (distance_to_zero > 0 && cnt >= distance_to_zero) as i64,
            )
        });

    z_count
}

fn extract_rotations(input: &str) -> Vec<Direction> {
    input
        .split("\n")
        .map(|line| {
            let mut chars = line.chars();
            let direction = chars.next().unwrap();
            let number = chars.collect::<String>().parse::<i64>().unwrap();

            return match direction {
                'R' => Direction::R,
                'L' => Direction::L,
                _ => panic!(),
            }(number);
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::solve_a;
    use super::solve_b;

    const TEST_INPUT: &str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn test_b() {
        let result = solve_b(TEST_INPUT.into());
        assert_eq!(result, 6);
    }

    #[test]
    fn test_a() {
        let result = solve_a(TEST_INPUT.into());
        assert_eq!(result, 3);
    }
}
