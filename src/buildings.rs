//! Bounded, all-or-nothing import of synthetic buildings. See BUILDINGS.md.

use std::ops::RangeInclusive;
use std::str::FromStr;

pub const EXAMPLE: &str = include_str!("../fixtures/buildings-v1.tsv");

const FORMAT: &str = "rustcity-buildings\t1";
const HEADER: &str = "id\tx_m\ty_m\tuse_kind\tcapacity\tuncertainty_m";
const MAX_BYTES: usize = 65_536;
const MAX_ROWS: usize = 256;
const MAX_ROW_BYTES: usize = 128;
const MAX_ID_BYTES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Home,
    Workplace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Building {
    pub id: String,
    pub x_m: i32,
    pub y_m: i32,
    pub use_kind: Use,
    pub capacity: u32,
    pub uncertainty_m: u32,
}

/// Return buildings in ascending ID order, rejecting the entire input on error.
pub fn parse(input: &str) -> Result<Vec<Building>, String> {
    if input.len() > MAX_BYTES {
        return Err(format!("Reduce the building table to {MAX_BYTES} bytes."));
    }
    let mut lines = input.lines();
    if lines.next() != Some(FORMAT) {
        return Err("Unsupported building format. Export a rustcity-buildings v1 table.".into());
    }
    if lines.next() != Some(HEADER) {
        return Err("Use the six column names in the example building table, in order.".into());
    }

    let mut buildings = Vec::new();
    for (i, line) in lines.enumerate() {
        if i >= MAX_ROWS {
            return Err(format!("Use at most {MAX_ROWS} buildings."));
        }
        let building = parse_row(line).map_err(|reason| format!("Line {}: {reason}", i + 3))?;
        buildings.push(building);
    }
    if buildings.is_empty() {
        return Err("Include at least one building.".into());
    }
    buildings.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    if buildings.windows(2).any(|pair| pair[0].id == pair[1].id) {
        return Err("Give each building a unique ID.".into());
    }
    Ok(buildings)
}

fn parse_row(line: &str) -> Result<Building, &'static str> {
    if line.len() > MAX_ROW_BYTES {
        return Err("Building row too long.");
    }
    let mut fields = line.split('\t');
    let shape = "Use exactly six tab-separated fields.";
    let id = fields.next().ok_or(shape)?;
    if id.len() > MAX_ID_BYTES
        || !id.starts_with(|c: char| c.is_ascii_lowercase())
        || !id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("Invalid building ID.");
    }
    let x_m = number(fields.next().ok_or(shape)?, -100_000..=100_000).ok_or("Invalid x_m.")?;
    let y_m = number(fields.next().ok_or(shape)?, -100_000..=100_000).ok_or("Invalid y_m.")?;
    let use_kind = match fields.next().ok_or(shape)? {
        "home" => Use::Home,
        "workplace" => Use::Workplace,
        _ => return Err("Use home or workplace."),
    };
    let capacity = number(fields.next().ok_or(shape)?, 1..=100).ok_or("Invalid capacity.")?;
    let uncertainty_m =
        number(fields.next().ok_or(shape)?, 0..=1_000).ok_or("Invalid uncertainty_m.")?;
    if fields.next().is_some() {
        return Err(shape);
    }
    Ok(Building {
        id: id.to_owned(),
        x_m,
        y_m,
        use_kind,
        capacity,
        uncertainty_m,
    })
}

fn number<T: FromStr + PartialOrd>(field: &str, range: RangeInclusive<T>) -> Option<T> {
    let value = field.parse().ok()?;
    (!field.starts_with('+') && range.contains(&value)).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    fn table(rows: &str) -> String {
        format!("{FORMAT}\n{HEADER}\n{rows}")
    }

    #[test]
    fn example_keeps_ids_and_values_when_reordered() {
        let buildings = parse(EXAMPLE).unwrap();
        let mut rows: Vec<_> = EXAMPLE.lines().skip(2).collect();
        rows.reverse();
        let reversed = rows.join("\r\n");
        assert_eq!(parse(&table(&reversed)).unwrap(), buildings);
        assert_eq!(buildings.len(), 4);
        assert!(buildings.windows(2).all(|pair| pair[0].id < pair[1].id));
        assert_eq!(buildings[0].id, "home-a");
        assert_eq!(buildings[0].x_m, -250);
        assert_eq!(buildings[0].uncertainty_m, 10);
        for (index, b) in buildings.iter().enumerate() {
            let expected = if index < 2 {
                (Use::Home, 2)
            } else {
                (Use::Workplace, 1)
            };
            assert_eq!((b.use_kind, b.capacity), expected);
        }
        let distances = |home: &Building| {
            buildings[2..]
                .iter()
                .map(|work| home.x_m.abs_diff(work.x_m) + home.y_m.abs_diff(work.y_m))
                .collect::<Vec<_>>()
        };
        assert_eq!(distances(&buildings[0]), [450, 1550]);
        assert_eq!(distances(&buildings[1]), [1050, 550]);
    }

    #[test]
    fn refuses_missing_headers_empty_tables_and_unknown_versions() {
        for invalid in [
            "",
            FORMAT,
            HEADER,
            &table(""),
            &EXAMPLE.replace("x_m", "y_m"),
        ] {
            assert!(parse(invalid).is_err());
        }
        let newer = EXAMPLE.replacen(FORMAT, "rustcity-buildings\t2", 1);
        assert!(parse(&newer).unwrap_err().contains("Export"));
    }

    #[test]
    fn refuses_whole_table_on_hostile_or_duplicate_last_row() {
        for row in [
            "home-a\t5\t5\tworkplace\t1\t0",
            "a\t0\t0\thome\t1",
            "a\t0\t0\thome\t1\t0\textra",
            "\t0\t0\thome\t1\t0",
            "<b>\t0\t0\thome\t1\t0",
            "../home\t0\t0\thome\t1\t0",
            "a\t+1\t0\thome\t1\t0",
            "a\t1.0\t0\thome\t1\t0",
            "a\t0\t0\tschool\t1\t0",
            "a\t-100001\t0\thome\t1\t0",
            "a\t0\t100001\thome\t1\t0",
            "a\t0\t0\thome\t0\t0",
            "a\t0\t0\thome\t101\t0",
            "a\t0\t0\thome\t4294967296\t0",
            "a\t0\t0\thome\t1\t-1",
            "a\t0\t0\thome\t1\t1001",
        ] {
            let err = parse(&format!("{}\n{row}", EXAMPLE.trim_end())).unwrap_err();
            assert!(!err.contains(row));
        }
    }

    #[test]
    fn enforces_byte_count_and_field_limits() {
        let row = |n| format!("{}\t-100000\t100000\thome\t100\t1000", "a".repeat(n));
        assert!(parse(&table(&row(MAX_ID_BYTES))).is_ok());
        assert!(parse(&table(&row(MAX_ID_BYTES + 1))).is_err());
        let mut rows = String::new();
        for i in 0..MAX_ROWS {
            writeln!(&mut rows, "b{i}\t0\t0\thome\t1\t0").unwrap();
        }
        assert_eq!(parse(&table(&rows)).unwrap().len(), MAX_ROWS);
        assert!(parse(&table(&(rows + &row(1)))).is_err());
        let long_row = "a".repeat(MAX_ROW_BYTES + 1);
        assert!(parse(&table(&long_row)).unwrap_err().contains("too long"));
        let oversized = "a".repeat(MAX_BYTES + 1);
        assert!(parse(&oversized).unwrap_err().contains("bytes"));
    }
}
