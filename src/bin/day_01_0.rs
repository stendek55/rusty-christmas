use std::error::Error;
use std::fs;
//use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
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

    println!("LÖSUNG ---->>{}<<---", result);

    Ok(())
}
