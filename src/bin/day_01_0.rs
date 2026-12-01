use std::error::Error;
use std::fs;
//use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY one-----###################");
    let list_ids = fs::read_to_string("inputs/day01-0.txt")?;
    //erzeuge vector von tupeln -> (id, anzahl)
    let mut numbers = vec![(1u16, 0u16)];

    //typecasting
    //let foo = u16::from_str("23");
    //println!("{:?}", foo); //Ok(23)

    for id in list_ids.lines() {
        //println!("->{id}");
        // String -> u16
        let id_int: u16 = id.trim().parse().unwrap();

        if let Some(num) = numbers.iter_mut().find(|num| num.0 == id_int) {
            num.1 += 1;
        } else {
            numbers.push((id_int, 1));
        }
    }
    //sortiert aufsteigend
    numbers.sort_by_key(|num| num.1);
    let sets = numbers.len();

    //holt id an letzter stelle
    //let bar = numbers.get(sets - 1).unwrap().0;
    //println!("{bar}");

    // finales ergebnis berechnen
    let result = numbers.get(sets - 1).unwrap().0 as u32
        * numbers.get(sets - 2).unwrap().0 as u32
        * numbers.get(sets - 3).unwrap().0 as u32;

    println!("###############-----PART one-----###################");
    //erste aufgabe die häufigsten drei IDs multipliziert
    println!("LÖSUNG drei_häufigste---->>{}<<---", result);

    //aufgabe teil zwei
    println!("###############-----PART two-----###################");
    let result_three_least = numbers.get(1).unwrap().0 as u32
        * numbers.get(2).unwrap().0 as u32
        * numbers.get(3).unwrap().0 as u32;
    println!("LÖSUNG drei_seltenste---->>{}<<---", result_three_least);

    // schöne lösung um die multiplikation in einer iteratorkette zu erledigen
    let better_result: u32 = numbers
        .iter() // iteriert übers tupel
        .skip(1) // überspringt den ersten wert, da bei mir (1, 0)
        .take(3) // nimmt die nächsten drei tupel
        .map(|num| num.0 as u32) // nimmt den ersten wert des tupels
        .product(); // und multipliziere einfach
    println!("{better_result}");

    Ok(())
}
