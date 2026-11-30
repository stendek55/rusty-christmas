use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Hello, world!");
    println!("lieber guter santa!");

    let input = fs::read_to_string("inputs/2026/day01.txt")?;
    println!("{}", input);

    for (index, wert) in input.lines().enumerate() {
        println!("zeile{}->{}", index, wert);
    }

    Ok(())
}
