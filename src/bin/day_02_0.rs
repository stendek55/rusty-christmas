use std::collections::HashMap;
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

    let steps = robot_steps(&rule, program);
    println!("##############-----PART one-----##################");
    println!("LÖSUNG---->>{steps}<<----");

    println!("##############-----PART two-----##################");
    //println!("program:::{program}");
    //println!("reorder-program:::{}", "test".to_string());
    let progr = longest_way(program);
    let steps = robot_steps(&rule, &progr);
    println!("LÖSUNG---->>{steps}<<----");
    Ok(())
}

fn robot_steps(rule: &[&str], program: &str) -> usize {
    let mut steps = 0;
    let mut index = 0;
    let mut prog_chars = program.chars();
    let mut char_now = prog_chars.next();

    // dauerschleife
    'ruless: loop {
        let waypoint = rule[index];
        //damit sich die festen regeln immer widerholen
        index += 1;
        if index > 5 {
            index = 0;
        }

        // wenn das programm seinen punkt erreicht dann den nächsten
        if char_now.unwrap().to_string() == waypoint && steps > 0 {
            char_now = prog_chars.next();
        }

        if char_now.is_none() {
            break 'ruless;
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
    let longer = "rvbgyo";

    for c in program.chars() {
        *prog_chars.entry(c).or_insert(0) += 1;
    }

    for l in longer.chars() {
        let num = *prog_chars.get(&l).unwrap_or(&0);

        // gesamtzahl der punkte werden hintereinander gesetzt
        for _ in 0..num {
            reorder.push(l);
        }
    }

    reorder
}
