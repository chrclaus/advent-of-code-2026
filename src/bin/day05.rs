use std::{collections::HashSet, error::Error};
use regex::Regex;

use advent_of_code_2026::read_input;

/// Eine enum ist ein Typ, der genau EINE von mehreren Varianten sein kann.
/// Jede Variante kann eigene Daten mittragen (hier: die Parameter A bzw. A und B).
#[derive(Debug, PartialEq, Clone)]
enum Action {
    Append(u64),         // [A]
    Mul(u64),            // [*A]
    Div(u64),            // [/A]
    Replace(char, char), // [A->B]
    Oct,                 // [oct]
    Bksp,                // [bksp]
}

/// Wandelt den Text zwischen den Klammern in eine Action um.
fn parse_action(text: &str) -> Result<Action, Box<dyn Error>> {
    // Varianten ohne Parameter: direkter Vergleich
    match text {
        "oct" => return Ok(Action::Oct),
        "bksp" => return Ok(Action::Bksp),
        _ => {}
    }

    // strip_prefix gibt Some(Rest) zurück, wenn der Text mit dem Präfix beginnt, sonst None
    if let Some(rest) = text.strip_prefix('*') {
        return Ok(Action::Mul(rest.parse()?));
    }
    if let Some(rest) = text.strip_prefix('/') {
        return Ok(Action::Div(rest.parse()?));
    }
    // split_once teilt am ersten Vorkommen des Trenners: "1->9" => Some(("1", "9"))
    if let Some((a, b)) = text.split_once("->") {
        let a = a.chars().next().ok_or("Replace: A fehlt")?;
        let b = b.chars().next().ok_or("Replace: B fehlt")?;
        return Ok(Action::Replace(a, b));
    }

    // Alles andere muss eine reine Zahl sein: [A]
    Ok(Action::Append(text.parse()?))
}

/// actions:    die bisher gewählte Kombination (wird nur gelesen)
/// available:  alle Aktionen des Taschenrechners (wird nur gelesen)
/// result_set: Sammelstelle für die Ergebnisse (wird verändert, daher &mut)
fn evaluate(actions: &[Action], available: &[Action], result_set: &mut HashSet<u64>) {
    if actions.len() < 3 {
        // es sind noch nicht 3 Actions zusammengestellt: jede verfügbare Action
        // einmal anhängen und mit der verlängerten Kombination weiter rekursieren
        for action in available {
            let mut next_actions: Vec<Action> = actions.to_vec(); // Kopie (braucht Clone)
            next_actions.push(action.clone());
            evaluate(&next_actions, available, result_set);
        }
    } else {
        //es sind 3 Actions zusammengestellt - werte die Actions aus und pushe den Wert in das Resultset. Doppelte Werte werden dabei überschrieben
        let mut value_num: u64 = 0;
        for action in actions {
            // So wertet man eine enum aus: match erzwingt, dass alle Varianten behandelt werden
            match action {
                Action::Append(a) => {
                    //println!("  hänge {a} an");
                    value_num = value_num * 10 + a;
                },
                Action::Mul(a) => {
                    //println!("  multipliziere mit {a}");
                    value_num *= a;
                }, 
                Action::Div(a) => {
                    //println!("  teile durch {a}")
                    value_num /= a;
                },
                Action::Replace(a, b) => {
                    //println!("  ersetze '{a}' durch '{b}'");
                    value_num = value_num.to_string().replace(*a, &b.to_string()).parse().unwrap();
                },
                Action::Oct => {
                    //println!("  wandle in Oktal um"); 
                    value_num = format!("{:o}", value_num).parse().unwrap();
                },
                Action::Bksp => {
                    //println!("  entferne letzte Ziffer");
                    value_num /= 10;
                },
            }
        }
        result_set.insert(value_num);
    }
}


const MAX_VALUE: u64 = 9999; // größter Wert, den das Display (4 Stellen) anzeigen kann

/// Wendet EINE Action auf einen Wert an. Würde das Ergebnis mehr als 4 Stellen
/// haben (oder ist die Rechnung ungültig), passiert nichts: der alte Wert bleibt.
fn apply(value: u64, action: &Action) -> u64 {
    let neu: Option<u64> = match action {
        Action::Append(a) => format!("{value}{a}").parse().ok(),
        Action::Mul(a) => value.checked_mul(*a),
        Action::Div(a) => value.checked_div(*a), // None bei Division durch 0
        Action::Replace(a, b) => value.to_string().replace(*a, &b.to_string()).parse().ok(),
        Action::Oct => format!("{:o}", value).parse().ok(),
        Action::Bksp => Some(value / 10),
    };
    // filter: Ergebnis nur akzeptieren, wenn es <= 9999 ist; sonst alter Wert
    neu.filter(|v| *v <= MAX_VALUE).unwrap_or(value)
}

/// Bei beliebig vielen Tastendrücken zählt nur, welche WERTE erreichbar sind,
/// nicht die Reihenfolge der Tasten. Es gibt höchstens 10000 Werte (0..=9999).
/// Daher: Breitensuche über die Werte, jeder Wert wird nur einmal expandiert.
fn evaluate_2(available: &[Action]) -> HashSet<u64> {
    let mut visited: HashSet<u64> = HashSet::new();
    let mut todo: Vec<u64> = vec![0]; // Startwert des Displays
    visited.insert(0);

    // pop() entnimmt den letzten Wert; die Schleife endet, wenn nichts mehr zu tun ist
    while let Some(value) = todo.pop() {
        for action in available {
            let next = apply(value, action);
            // insert gibt true zurück, wenn der Wert NEU war
            if visited.insert(next) {
                todo.push(next);
            }
        }
    }
    visited
}

fn main() -> Result<(), Box<dyn Error>> {
    let input: String = read_input(5)?;
    //let input: String = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string();

    let re = Regex::new(r"\[([^\]]+)\]")?;

    // Erst alle Buttons einmal parsen, dann nur noch mit dem Vec arbeiten
    let mut available: Vec<Action> = Vec::new();
    for caps in re.captures_iter(&input) {
        available.push(parse_action(&caps[1])?);
    }

    let mut result: HashSet<u64> = HashSet::new();
    evaluate(&[], &available, &mut result);

    // werte Hashset aus und addiere alle Nummern zusammen
    let mut value: u64 = 0;
    for number in result {
        value += number;
    }
    println!("Aufgabe 1 von Tag-5: {value}");


    let result: HashSet<u64> = evaluate_2(&available);
    let value: u64 = result.iter().sum();
    println!("Aufgabe 2 von Tag-5: {value}");


    Ok(())
}
