use advent_of_code_rust::y2026;

fn main() {
    let input = std::fs::read_to_string("input/2026/day01_input.txt")
        .expect("missing input/2026/day01_input.txt");
    println!("Part 1: {}", y2026::day01::part_one(&input));
    println!("Part 2: {}", y2026::day01::part_two(&input));
}
