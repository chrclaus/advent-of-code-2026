use std::collections::HashMap;
use std::error::Error;

use advent_of_code_2026::read_input;

/// Gruppiert die Zahlen nach Wert und zählt die Vorkommen.
fn count_by_value(numbers: &[i64]) -> HashMap<i64, usize> {
    let mut counts = HashMap::new();
    for &n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }
    counts
}

fn main() -> Result<(), Box<dyn Error>> {
    //lese den Input ein
    let input = read_input(1)?;

    // erstelle Vector
    let numbers = input.split_whitespace().map(str::parse::<i64>).collect::<Result<Vec<_>, _>>()?;

    // zähle Einträge
    let mut entries: Vec<(i64, usize)> = count_by_value(&numbers).iter().map(|(&v, &c)| (v, c)).collect();

    // sortiere Einträge
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    if entries.len() < 3 {
        return Err("weniger als 3 verschiedene Zahlen vorhanden".into());
    }

    let mut product: i64 = 1;
    for &(value, count) in entries.iter().take(3) {
        println!("Faktor: {value} ({count}x)");
        product *= value;
    }
    println!("Aufgabe 1 von Tag-1: {product}");

    let mut product: i64 = 1;
    for &(value, count) in entries.iter().rev().take(3) {
        println!("Faktor: {value} ({count}x)");
        product *= value;
    }
    println!("Aufgabe 2 von Tag-1: {product}");

    Ok(())
}
