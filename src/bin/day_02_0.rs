use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("##############-----AHOI robot-----##################");
    println!("##############------day TWO-----##################");
    let rule = ["r", "o", "y", "g", "b", "v"];

    // unwrap holt es aus Some() heraus
    // default erstellt leeren string
    let program = fs::read_to_string("inputs/day02.txt").unwrap_or_default();
    let program = program.trim();

    let mut steps = 0;
    let mut index = 0;
    let mut prog_chars = program.chars();
    let mut char_now = prog_chars.next();

    'ruless: loop {
        let waypoint = rule[index];
        index += 1;
        if index > 5 {
            index = 0;
        }

        if char_now.unwrap().to_string() == waypoint && steps > 0 {
            char_now = prog_chars.next();
        }

        if char_now.is_none() {
            break 'ruless;
        }
        steps += 1;
    }
    println!("##############-----PART one-----##################");
    println!("LÖSUNG---->>{steps}<<----");

    Ok(())
}
