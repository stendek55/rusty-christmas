use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY-----###################");
    let my_input = fs::read_to_string("inputs/2026/day03e.txt")?;
    let my_input = my_input.trim();

    let mut quad_trees = 0;

    // erstelle zweidimensionales grid um die einzelnen bäume gut zu erkenen
    // forrest[y][x]
    let forrest: Vec<Vec<char>> = my_input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    // geht über jede stelle im walt
    for (y, line) in forrest.iter().enumerate() {
        for (x, tree) in forrest[y].iter().enumerate() {
            println!("y{}x{}", y, x);
            println!("tree{tree}");

            // ein baum gefunden
            if *tree == '#' {
                println!("baum");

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
    //println!("LÖSUNG--->>{}<<---", foo);

    Ok(())
}
