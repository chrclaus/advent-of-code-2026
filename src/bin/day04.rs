use std::error::Error;

use advent_of_code_2026::read_input;


fn calculate_periode(periode: usize, input: &str) -> bool {
    let mut merker: Vec<Option<u8>> = vec![None; periode];

    for (i, &zeichen) in input.as_bytes().iter().enumerate() {
        if zeichen == b'?' {
            continue;
        }
        let restklasse = i % periode;
        match merker[restklasse] {
            None => merker[restklasse] = Some(zeichen),
            Some(bekannt) if bekannt != zeichen => return false,
            Some(_) => {}
        }
    }
    true     
}

fn main() -> Result<(), Box<dyn Error>> {
    let input: String = read_input(4)?;
    //let input: String  = "o??v???y".to_string();
    //let input: String  = "rgbrgbrgbr".to_string();
    //let input: String  = "????r".to_string();
    let mut result: usize = 0;

    for line in input.lines() {        
        for periode in 1..=line.len() {            
            if calculate_periode(periode, line) {
                // es würde eine gültige Periode gefunden, der aktuelle Input kann abgebrochen werden
                result += periode;
                break;
            } else {
                // die Perdiode passt nicht, gehe weiter zur nächsten Periode
                continue;
            }
        }
    }
    println!("Aufgabe 1 von Tag-4: {result}");

    let mut result: usize = 0;
    let mut giant_input: String = "".to_string();
    for line in input.lines() {     
        giant_input += line;
    }
    for periode in 1..=giant_input.len() {            
        if calculate_periode(periode, &giant_input) {
            // es würde eine gültige Periode gefunden, der aktuelle Input kann abgebrochen werden
            result += periode;
            break;
        } else {
            // die Perdiode passt nicht, gehe weiter zur nächsten Periode
            continue;
        }
    }    
    println!("Aufgabe 2 von Tag-4: {result}");


    Ok(())
}