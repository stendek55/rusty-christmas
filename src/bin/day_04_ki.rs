use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("inputs/2026/day04.txt")?;

    let sum: usize = input.lines().map(|barcode| min_length(barcode)).sum();

    println!("Ergebnis: {sum}");

    Ok(())
}

fn min_length(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();

    for len in 1..=bytes.len() {
        let mut pattern = vec![0u8; len];
        let mut valid = true;

        for (pos, &color) in bytes.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = &mut pattern[pos % len];

            if *slot == 0 {
                *slot = color;
            } else if *slot != color {
                valid = false;
                break;
            }
        }

        if valid {
            return len;
        }
    }

    bytes.len()
}
