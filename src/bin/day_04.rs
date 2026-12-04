use std::collections::HashMap;
use std::error::Error;
use std::{char, fs, usize};

const BC_COL: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY-----###################");
    let my_input = fs::read_to_string("inputs/2026/day04e.txt")?;
    let my_input = my_input.trim();
    let mut einser = 0;

    println!("{:?}", my_input);

    for bc in my_input.lines() {
        println!("{bc}");

        let mut bc_chars: Vec<char> = vec![];
        let mut char_in_bc: HashMap<char, u8> = HashMap::<char, u8>::new();
        let bc_length = bc.len();
        println!("länge barcode{}", bc_length);

        for idx in 1..=bc_length {
            let bc_modulo: HashMap<usize, char> = HashMap::new();

            let sign = bc_chars[idx - 1];
            if bc_chars[idx - 1] != '?' {
                let mod_pos = bc_length % idx;
            }
        }

        for c in bc.chars() {
            println!("{c}");
            if c != '?' {
                char_in_bc.entry(c).or_default();
                bc_chars.push(c);
            }
        }

        if char_in_bc.len() <= 1 {
            einser += 1;
        }

        println!("hasmap was in bcode->{:?}", char_in_bc);

        /*
        if char_in_bc.len() == 2 {
            println!("bc chars{:?}", bc_chars);
            let a = bc_chars.get(0);
            let b = bc_chars.get(1);

            println!("einzelne bei zweien {:?} {:?}", a, b);
        }*/

        println!("{:?}", bc_chars);
    }

    let isses = match_test("rgbi", "rgbrgbrgbrg");
    println!("{isses}");

    let foo = 23;

    println!("###############-----PART one-----###################");
    println!("LÖSUNG---->>{}<<---", foo);
    println!("LÖSUNG-einser--->>{}<<---", einser);
    for bc in my_input.lines() {
        let ergebnis = match_test(bc);
        println!("{bc} -> {ergebnis}");
    }
    println!("LÖSUNG---->>{}<<---", foo);

    println!("###############-----PART two-----###################");
    println!("LÖSUNG--->>{}<<---", foo);

    //alle_varianten("??bg?v??");

    Ok(())
}

fn match_test(input: &str, output: &str) -> usize {
    println!("im match test");

    let mut char_in_bc: HashMap<char, u8> = HashMap::<char, u8>::new();
    let bc_length = output.len();
    println!("länge barcode{}", bc_length);

    for c in output.chars() {
        println!("{c}");
        if c != '?' {
            char_in_bc.entry(c).or_default();
        }
    }

    if char_in_bc.len() <= 1 {
        return 1;
    }

    let ziel_laenge = output.len();
    let mut versuch = String::new();

    while versuch.len() < ziel_laenge {
        versuch.push_str(input);
    }

    versuch.truncate(ziel_laenge);

    //versuch == output
    23
}

fn create_alle() {}

fn alle_varianten(muster: &str) {
    println!("funktion ALLE farainten");
    for i in 0..muster.len() {
        println!("{i}");
    }
    let mut char_in_bc: HashMap<char, u8> = HashMap::<char, u8>::new();
    let bc_length = muster.len();
    println!("länge barcode{}", bc_length);

    for c in muster.chars() {
        println!("{c}");
        char_in_bc.entry(c).or_default();

        //for chs in 0..char_in_bc.len() {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_all_questions() {
        let muster = "?????";
        let sol = "o";
        let result = match_test(sol, muster);

        assert_eq!(result, 1);
    }

    #[test]
    fn tests_nur_ein_buchstabe() {
        let muster = "???o???";

        let sol = "o";
        let result = match_test(sol, muster);

        assert_eq!(result, 1);
    }
}
