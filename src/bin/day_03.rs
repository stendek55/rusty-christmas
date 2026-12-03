use std::collections::HashSet;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY-----###################");
    let my_input = fs::read_to_string("inputs/2026/day03.txt")?;
    let my_input = my_input.trim();

    let mut quad_trees = 0;

    // erstelle zweidimensionales grid um die einzelnen bäume gut zu erkenen
    // forrest[y][x]
    let forrest: Vec<Vec<char>> = my_input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    // alle baumpositionen sammeln
    let mut trees = Vec::new();

    // geht über jede stelle im walt
    for (y, line) in forrest.iter().enumerate() {
        for (x, tree) in forrest[y].iter().enumerate() {
            println!("y{}x{}", y, x);
            println!("tree{tree}");

            // ein baum gefunden
            if *tree == '#' {
                println!("baum");
                trees.push((y as isize, x as isize));

                // dann gib alle weitere baumpositionen auf der reihe
                let pos_next_trees: Vec<usize> = line
                    .iter()
                    .enumerate()
                    .skip(x + 1)
                    .filter_map(|(index, &c)| (c == '#').then_some(index))
                    .collect();

                println!("{:?}", pos_next_trees);

                // geht über alle weiteren bäume der reihe
                for nexts in pos_next_trees {
                    let dist = nexts - x;
                    println!("nächster baum an...{}...und {}entfernt", nexts, dist);

                    // steht auf den ecken auch ein baum
                    if y + dist < forrest.len() {
                        let rechts = forrest[y][nexts] == *tree;
                        let rechts_unten = forrest[y + dist][nexts] == *tree;
                        let unten = forrest[y + dist][x] == *tree;

                        if rechts && rechts_unten && unten {
                            println!("###########baum im quadrat###############");
                            quad_trees += 1;
                        }
                    }
                }
            }
        }
    }

    println!("###############-----PART one-----###################");
    println!("LÖSUNG---->>{}<<---", quad_trees);

    println!("###############-----PART two-----###################");
    // HashSet verhindert, dass dasselbe quadrat mehrfach gezählt wird
    let mut squares = HashSet::new();

    // zwei bäume als erste quadratseite auswählen
    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            let a = trees[i];
            let b = trees[j];

            // bewegungsvektor
            //       // dy = veränderung der zeile
            // dx = veränderung der spalte
            let dy = b.0 - a.0;
            let dx = b.1 - a.1;

            // senkrechter bewegungsvektor
            let perpendicular = [(-dx, dy), (dx, -dy)];

            // beide möglichen drehrichtungen prüfen
            for (py, px) in perpendicular {
                let c = (a.0 + py, a.1 + px);
                let d = (b.0 + py, b.1 + px);

                // prüfen ob beide fehlenden ecken bäume sind
                if trees.contains(&c) && trees.contains(&d) {
                    let mut square = [a, b, c, d];

                    // quadrat eindeutig speichern
                    square.sort();

                    squares.insert(square);
                }
            }
        }
    }

    println!("###############-----PART TWO-----###################");
    println!("LÖSUNG---->>{}<<---", squares.len());

    Ok(())
}
