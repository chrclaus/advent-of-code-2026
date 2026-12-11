use std::error::Error;

use advent_of_code_2026::read_input;

fn main() -> Result<(), Box<dyn Error>> {
    //lese den Input ein
    let input = read_input(2)?;

    // die 6 Wegpunkte der runden Wegstrecke
    let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    // Schrittzähler
    let mut steps: usize = 0;

    // Rest des Inputs, von dem vorne jeweils der nächste Zielwegpunkt abgeschnitten wird
    let mut rest = input.trim();

    while let Some(target) = rest.chars().next() {
        rest = &rest[target.len_utf8()..];

        // laufe Schritt für Schritt, bis der Zielwegpunkt erreicht ist
        loop {
            steps += 1;
            if waypoints[steps % waypoints.len()] == target {
                break;
            }
        }
    }

    println!("Aufgabe 1 von Tag-2: {steps}");

    // Schrittzähler zurücksetzen
    let mut steps: usize = 0;

    // sortiere den Input nach der Reihenfolge r < v < b < g < y < o (weitester Weg zuerst)
    let mut input2: Vec<char> = input.trim().chars().collect();
    input2.sort_by_key(|c| {
        let index = waypoints.iter().position(|w| w == c).unwrap_or(0);
        (waypoints.len() - index) % waypoints.len()
    });

    // zurück in einen String wandeln, damit die Schleife wie in Aufgabe 1 arbeiten kann
    let input2: String = input2.into_iter().collect();
    let mut rest = input2.as_str();
    while let Some(target) = rest.chars().next() {
        rest = &rest[target.len_utf8()..];

        // laufe Schritt für Schritt, bis der Zielwegpunkt erreicht ist
        loop {
            steps += 1;
            if waypoints[steps % waypoints.len()] == target {
                break;
            }
        }
    }

    println!("Aufgabe 2 von Tag-2: {steps}");

    Ok(())
}
