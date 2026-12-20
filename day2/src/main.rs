use std::fs;

const COLORS: &str = "roygbv"; // We declare the red, orange, yellow, green, blue, violet colors

fn dist(program: &str) -> u64 {
    let mut pos = 0usize; // We take the base position at 0 and use mut because the variable will change
    let mut total = 0u64;

    for chars in program.trim().chars() {
        let target = COLORS.find(chars).expect("invalid color"); // We search for all colors given in the input
        let d = (target + 6 - pos) % 6;
        total += if d == 0 { 6 } else { d as u64 };
        pos = target;
    }
    total
}

fn main() {
    let input = fs::read_to_string("program.txt").expect("error trying to read program.txt"); // We read the file named program.txt containing the given input
    println!("{}", dist(&input)); // Then we print the result of the cdist function called for input
}
