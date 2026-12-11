use std::collections::HashSet;
use std::error::Error;
use std::time::Instant;

use advent_of_code_2026::read_input;

const TREE: u8 = b'#';

/// Wandelt den Input in ein Grid aus Bytes um (eine Zeile = ein `&[u8]`).
/// Leere Zeilen (z. B. am Dateiende) werden ignoriert.
fn parse_grid(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::as_bytes)
        .collect()
}

/// Position als (Zeile, Spalte). Vorzeichenbehaftet, weil Vektoren auch nach links
/// oder oben zeigen dürfen und Zwischenergebnisse negativ werden können.
type Pos = (isize, isize);

/// Sammelt die Positionen aller Bäume in einem `HashSet` für schnelle Lookups.
fn collect_trees(grid: &[&[u8]]) -> HashSet<Pos> {
    let mut trees = HashSet::new();
    for (row, line) in grid.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == TREE {
                trees.insert((row as isize, col as isize));
            }
        }
    }
    trees
}

/// Dreht einen Vektor `(dr, dc)` um 90° in einen festen Drehsinn.
fn rotate90(v: Pos) -> Pos {
    (-v.1, v.0)
}

/// Addiert einen Vektor auf eine Position.
fn add(p: Pos, v: Pos) -> Pos {
    (p.0 + v.0, p.1 + v.1)
}

/// Nur waagerechte oder senkrechte Kanten (Aufgabe 1).
fn is_axis_parallel(v: Pos) -> bool {
    v.0 == 0 || v.1 == 0
}

/// Jeder Kantenvektor ist erlaubt (Aufgabe 2).
fn any_vector(_v: Pos) -> bool {
    true
}

/// Zählt Quadrate, deren Kantenvektoren von `accept` zugelassen werden.
///
/// Jedes geordnete Baumpaar `(a, b)` ist eine mögliche Kante mit dem Vektor `v = b - a`.
/// Dreht man `v` um 90° zu `w`, müssen auch `a + w` und `b + w` Bäume sein.
/// Ein Quadrat hat 4 Kanten, die im selben Drehsinn durchlaufen werden, und jede davon
/// wird einmal gefunden. Deshalb wird am Ende durch 4 geteilt.
///
/// `accept` entscheidet, welche Kantenvektoren zugelassen sind. Damit lässt sich die
/// Funktion für beide Aufgaben verwenden: `is_axis_parallel` für Aufgabe 1, `any_vector`
/// für Aufgabe 2.
fn count_squares_by_vectors(trees: &HashSet<Pos>, accept: impl Fn(Pos) -> bool) -> usize {
    let mut total = 0;
    for &a in trees {
        for &b in trees {
            if a == b {
                continue;
            }
            let v = (b.0 - a.0, b.1 - a.1);
            if !accept(v) {
                continue;
            }
            let w = rotate90(v);
            if trees.contains(&add(a, w)) && trees.contains(&add(b, w)) {
                total += 1;
            }
        }
    }
    total / 4
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(3)?;
    let grid = parse_grid(&input);

    // alle Zeilen müssen gleich lang sein, sonst wären die Indexzugriffe nicht sicher
    if let Some(first) = grid.first() {
        if grid.iter().any(|line| line.len() != first.len()) {
            return Err("Grid hat Zeilen unterschiedlicher Länge".into());
        }
    }

    let trees = collect_trees(&grid);
    let start = Instant::now();
    let result = count_squares_by_vectors(&trees, is_axis_parallel);
    println!(
        "Aufgabe 1 von Tag-3 (Vektor-Variante): {result} ({:?})",
        start.elapsed()
    );

    let start = Instant::now();
    let result = count_squares_by_vectors(&trees, any_vector);
    println!(
        "Aufgabe 2 von Tag-3 (Vektor-Variante): {result} ({:?})",
        start.elapsed()
    );

    Ok(())
}