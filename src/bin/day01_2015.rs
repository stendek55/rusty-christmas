use std::error::Error;
use std::fs;
//use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY one-----###################");
    let klammern = fs::read_to_string("inputs/2015/day01.txt")?;
    let klammern = klammern.trim();

    let mut floor = 0;
    let mut steps = 1;

    for klm in klammern.chars() {
        if klm == '(' {
            floor += 1;
        } else {
            floor -= 1;
        }

        if floor == -1 {
            break;
        }

        steps += 1;
    }
    println!("lösung--->{floor}");
    println!("lösung--->bis in keller so viele schritte:{steps}");
    Ok(())
}
