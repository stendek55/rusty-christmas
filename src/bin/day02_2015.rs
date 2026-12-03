use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("ahoi santa!");
    println!("###############-----DAY one-----###################");
    let pakets = fs::read_to_string("inputs/2015/day02.txt")?;
    let pakets = pakets.trim();
    //println!("{:?}", pakets);
    let mut gesamt = 0;
    let mut band = 0;

    for pkt in pakets.lines() {
        let mut laengen: Vec<u8> = Vec::new();

        let seiten = pkt.split('x');
        for stn in seiten {
            laengen.push(stn.parse()?);
        }

        laengen.sort();

        let a = laengen[0] as usize;
        let b = laengen[1] as usize;
        let c = laengen[2] as usize;

        //part one
        let kleen = a * b;
        let flaeche_pak: usize = 2 * a * b + 2 * b * c + 2 * c * a;
        gesamt += flaeche_pak + (kleen);

        //part two
        let wrap = a + a + b + b;
        let bow = a * b * c;
        band += wrap + bow;
    }

    println!("lösung--->{gesamt}");
    println!("lösung geschenkband--->{band}");

    Ok(())
}
