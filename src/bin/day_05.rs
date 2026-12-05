use std::error::Error;
use std::fs;

//[A]
fn append(aktuell: i32, input: i32) -> i32 {
    let result: i32;
    if aktuell == 0 {
        result = input;
        result
    } else {
        result = format!("{aktuell}{input}").parse().unwrap();
        result
    }
}

//[*A]
fn multipli(aktuell: i32, input: i32) -> i32 {
    aktuell * input
}

//[/A]
fn divide(aktuell: i32, input: i32) -> i32 {
    if input == 0 {
        panic!("das universum explodiert");
    } else {
        aktuell / input
    }
}

//[A->B]
fn replace(aktuell: i32, von: &str, nach: &str) -> i32 {
    aktuell.to_string().replace(von, nach).parse().unwrap()
}

//[oct]
fn to_octal(aktuell: i32) -> i32 {
    format!("{aktuell:o}").parse().unwrap()
}

//[bksp]
fn removes_right(aktuell: i32) -> i32 {
    if aktuell < 10 { 0 } else { aktuell / 10 }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY-----###################");
    let my_input = fs::read_to_string("inputs/2026/day05.txt")?;
    let my_input = my_input.trim();

    println!("{:?}", my_input);

    let foo = 23;

    println!("###############-----PART one-----###################");
    println!("LÖSUNG---->>{}<<---", foo);

    println!("###############-----PART two-----###################");
    println!("LÖSUNG--->>{}<<---", foo);

    Ok(())
}

//#########################################################################
//###########################-----UNIT-TESTS-----##########################
//#########################################################################
#[cfg(test)]
mod tests {
    use super::*;

    //################-------BUTTONS---------################
    //################---------[A]-----------################
    #[test]
    fn tests_appand_0_23() {
        let aktuell = 0;
        let input = 23;

        assert_eq!(append(aktuell, input), 23);
    }
    #[test]
    fn tests_appand_23_42() {
        let aktuell = 23;
        let input = 42;

        assert_eq!(append(aktuell, input), 2342);
    }
    //################---------[*A]-----------################
    #[test]
    fn tests_multipli_23_mal_0() {
        let aktuell = 0;
        let input = 23;

        assert_eq!(multipli(aktuell, input), 0);
    }
    #[test]
    fn tests_multipli_23_mal_42() {
        let aktuell = 23;
        let input = 42;

        assert_eq!(multipli(aktuell, input), 966);
    }

    //################---------[/A]-----------################
    #[test]
    fn tests_dividide_118_durch_7() {
        let aktuell = 118;
        let input = 7;
        assert_eq!(divide(aktuell, input), 16);
    }
    #[test]
    fn tests_divide_17_dive_7() {
        let aktuell = 16;
        let input = 7;
        assert_eq!(divide(aktuell, input), 2);
    }

    //################---------[A->B]-----------################
    #[test]
    fn tests_replace_101_to_808() {
        //button [1->8]
        let aktuell = 101;
        let von = "1";
        let nach = "8";
        assert_eq!(replace(aktuell, von, nach), 808);
    }
    #[test]
    fn tests_replace_0_to_8() {
        //button [1->8]
        let aktuell = 0;
        let von = "0";
        let nach = "8";
        assert_eq!(replace(aktuell, von, nach), 8);
    }

    //###################---------[oct]-----------##################
    #[test]
    fn tests_replace_displayed_value_to_octal_representation() {
        let aktuell = 123;
        let oktal = 173;

        assert_eq!(to_octal(aktuell), oktal);
    }
    #[test]
    fn tests_replace_173_to_octal_255() {
        let aktuell = 173;
        let oktal = 255;

        assert_eq!(to_octal(aktuell), oktal);
    }

    //#####################----------[bksp]--------##################
    #[test]
    fn tests_wenn_zahl_mit_mehr_als_zwei_stellen_dann_letzte_abtrennen() {
        let aktuel = 23;
        let ziel = 2;
        assert_eq!(removes_right(aktuel), ziel);

        let aktuel = 2342;
        let ziel = 234;
        assert_eq!(removes_right(aktuel), ziel);
    }
    #[test]
    fn tests_wenn_zahl_mit_weniger_als_zwei_stellen_dann_0() {
        let aktuel = 9;
        let ziel = 0;
        assert_eq!(removes_right(aktuel), ziel);

        let aktuel = 0;
        assert_eq!(removes_right(aktuel), ziel);
    }
}
