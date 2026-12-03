use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY-----###################");
    let my_input = fs::read_to_string("inputs/2026/day03.txt")?;
    let my_input = my_input.trim();

    println!("{:?}", my_input);

    let foo = 23;

    println!("###############-----PART one-----###################");
    println!("LÖSUNG---->>{}<<---", foo);

    println!("###############-----PART two-----###################");
    println!("LÖSUNG--->>{}<<---", foo);

    Ok(())
}
