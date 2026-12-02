use std::collections::HashMap;
use std::error::Error;
use std::fs;

// direkt als char speichern (um späteres wandeln von str zu char zu vermeiden)
const RULE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> Result<(), Box<dyn Error>> {
    println!("##############-----AHOI robot-----##################");
    println!("##############------day TWO-----##################");

    let program = fs::read_to_string("inputs/day02.txt")?;
    let program = program.trim();

    println!("##############-----PART one-----##################");
    let steps = robot_steps(&RULE, program);
    println!("LÖSUNG---->>{steps}<<----");

    println!("##############-----PART two-----##################");
    let progr = longest_way(program);
    let steps_part_two = robot_steps(&RULE, &progr);
    println!("LÖSUNG---->>{steps_part_two}<<----");

    Ok(())
}

fn robot_steps(rule: &[char], program: &str) -> usize {
    let mut steps = 0;
    let mut prog_chars = program.chars();
    let mut char_now = prog_chars.next();

    // Repeat the rule cycle forever.
    for &waypoint in rule.iter().cycle() {
        // wenn das programm seinen punkt erreicht dann den nächsten
        // char_now ist auch Option<char>
        if char_now == Some(waypoint) && steps > 0 {
            char_now = prog_chars.next();
        }

        if char_now.is_none() {
            break;
        }
        //schrittzähler
        steps += 1;
    }

    steps
}

fn longest_way(program: &str) -> String {
    let mut prog_chars = HashMap::new();
    let mut reorder = String::new();

    // ich habe einfach die regeln umgeordnet das auomatisch immer der weiteste genommen wird
    const LONGEST: &str = "rvbgyo";

    for c in program.chars() {
        // default ist hier automatisch die 0
        // die variante habe ich von day01
        *prog_chars.entry(c).or_default() += 1;
    }

    for point in LONGEST.chars() {
        let count = *prog_chars.get(&point).unwrap_or(&0);

        // gesamtzahl der punkte werden hintereinander gesetzt
        for _ in 0..count {
            reorder.push(point);
        }
    }

    reorder
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_algorythmus_with_examples() {
        let program = "obbvb";
        let result = robot_steps(&RULE, program);

        assert_eq!(result, 16);
    }
}
