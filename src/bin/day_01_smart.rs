use std::collections::HashMap;
use std::error::Error;
use std::fs;

// das finde ich eine gute variante
// -> musste mir hierfür aber bisschen von ki helfen lassen
fn main() -> Result<(), Box<dyn Error>> {
    let list_ids = fs::read_to_string("inputs/day01example.txt")?;

    // hashmap initialisieren (key, value)
    // hinwies -> hashmaps lassen sich nicht sortieren
    let mut ids = HashMap::new();

    // gehe über alle inputs
    for id in list_ids.lines() {
        // prüft ob key schon vorhanden
        // dann value = 0 und sonst plus 1
        *ids.entry(id).or_insert(0) += 1;
    }

    // erstellt vector aus hashmap
    let mut sorted: Vec<_> = ids.iter().collect();

    // hinweis -> das sort_by läuft mehrfach durch
    // dann gelingt auch die sortierung nur übers nachbartauschen
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    // und hier die multiplikationen in einem ritt
    let res: u32 = sorted
        .iter()
        .take(3)
        .map(|num| num.0.parse::<u32>().unwrap())
        .product();

    println!("{res}");

    Ok(())
}
