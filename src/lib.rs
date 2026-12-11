use std::error::Error;
use std::fs;
use std::path::PathBuf;

/// Pfad zur Eingabedatei eines Tages: `inputs/dayNN.txt` im Projektverzeichnis.
/// `CARGO_MANIFEST_DIR` wird beim Kompilieren eingesetzt, der Pfad ist also
/// unabhängig vom Arbeitsverzeichnis.
pub fn input_path(day: u32) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"))
}

/// Liest die Eingabe des angegebenen Tages vollständig als Text.
pub fn read_input(day: u32) -> Result<String, Box<dyn Error>> {
    let path = input_path(day);
    fs::read_to_string(&path).map_err(|e| {
        Box::<dyn Error>::from(format!("Eingabe {} nicht lesbar: {e}", path.display()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pfad_hat_zweistellige_tagesnummer() {
        let path = input_path(3);
        assert!(path.ends_with("inputs/day03.txt"));
    }

    #[test]
    fn fehlende_datei_liefert_fehler() {
        assert!(read_input(99).is_err());
    }
}
