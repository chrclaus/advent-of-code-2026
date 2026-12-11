use std::collections::HashMap;
use std::error::Error;
use std::num::ParseIntError;

use advent_of_code_2026::read_input;

/// Wandelt alle durch Whitespace getrennten Tokens in Ganzzahlen um.
/// `collect()` sammelt die einzelnen `Result`s zu einem `Result<Vec<_>, _>`
/// und bricht beim ersten Fehler ab.
fn parse_numbers(input: &str) -> Result<Vec<i64>, ParseIntError> {
    input.split_whitespace().map(str::parse).collect()
}

/// Gruppiert die Zahlen nach Wert und zählt die Vorkommen.
fn count_by_value(numbers: &[i64]) -> HashMap<i64, usize> {
    let mut counts = HashMap::new();
    for &n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }
    counts
}

/// Sortiert absteigend nach Anzahl, bei gleicher Anzahl absteigend nach Wert.
fn sorted_entries(counts: &HashMap<i64, usize>) -> Vec<(i64, usize)> {
    let mut entries: Vec<(i64, usize)> = counts.iter().map(|(&v, &c)| (v, c)).collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    entries
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(1)?;

    let numbers = parse_numbers(&input)?;
    let entries = sorted_entries(&count_by_value(&numbers));
    if entries.len() < 3 {
        return Err("weniger als 3 verschiedene Zahlen vorhanden".into());
    }

    let mut product: i64 = 1;
    for &(value, count) in entries.iter().take(3) {
        println!("Faktor: {value} ({count}x)");
        product *= value;
    }
    println!("Produkt: {product}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sortiert_nach_anzahl_absteigend() {
        let numbers = parse_numbers("1 2 2 3 3 3 4 4 4 4").unwrap();
        let entries = sorted_entries(&count_by_value(&numbers));
        assert_eq!(entries, vec![(4, 4), (3, 3), (2, 2), (1, 1)]);
    }

    #[test]
    fn gleiche_anzahl_groesste_zahl_zuerst() {
        let numbers = parse_numbers("5 7").unwrap();
        let entries = sorted_entries(&count_by_value(&numbers));
        assert_eq!(entries, vec![(7, 1), (5, 1)]);
    }

    #[test]
    fn ungueltige_zahl_liefert_fehler() {
        assert!(parse_numbers("1 abc").is_err());
    }
}
