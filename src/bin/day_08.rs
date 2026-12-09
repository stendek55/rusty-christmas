use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY-----###################");
    let my_input = fs::read_to_string("inputs/2026/input_day8e.txt")?;
    let my_input = my_input.trim();
    println!("{:?}", my_input);
    let mut seed = "vfdshmpk".to_string();
    let passwort_start = 1666;
    let passwort_length = 16;

    let mut neue_chars: Vec<char>;

    for i in 1..555 {
        neue_chars = seed.chars().skip(i - 1).take(i).collect();
        println!("{:?}", neue_chars);

        for ni in neue_chars.iter().rev() {
            println!("{:?}", ni);
            seed.push(*ni);
        }
    }
    println!("{seed}");

    let foo = 23;

    println!("###############-----PART one-----###################");
    println!(
        "LÖSUNG---->>{}<<---",
        &seed[passwort_start - 1..=passwort_start + passwort_length - 2]
    );

    println!("###############-----PART two-----###################");
    println!("LÖSUNG--->>{}<<---", foo);

    Ok(())
}
