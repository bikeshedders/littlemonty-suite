//! Verify the JSON batches in solutions/ and render the solved-challenges table.

use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    io::Write,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    solvers: Vec<String>,
    method: String,
    platform: Option<String>,
    solutions: Vec<Solution>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Solution {
    bits: usize,
    scalar: String,
    time: Option<String>,
}

#[derive(Default)]
struct Scoreboard {
    rows: BTreeMap<usize, String>,
    handles: BTreeSet<String>,
}

impl Scoreboard {
    fn add_batch(&mut self, path: &Path, json: &[u8]) -> Result<()> {
        let mut batch: Batch = serde_json::from_slice(json)?;
        batch.solutions.sort_by_key(|s| s.bits);
        let expected = run_filename(&batch.solutions)?;
        if !path.ends_with(&expected) {
            return Err(format!("expected filename {expected} for this run").into());
        }
        if batch.solvers.is_empty() {
            return Err("a batch needs at least one solver".into());
        }
        let method = cell(&batch.method)?;
        let platform = cell(batch.platform.as_deref().unwrap_or("—"))?;
        let mut credits = Vec::new();
        for name in &batch.solvers {
            if let Some(handle) = name.strip_prefix('@') {
                if handle.is_empty()
                    || !handle
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || c == b'-')
                {
                    return Err(format!("invalid GitHub handle {name:?}").into());
                }
                let id = handle.to_ascii_lowercase();
                credits.push(format!("[{name}][solver-{id}]"));
                self.handles.insert(id);
            } else {
                credits.push(cell(name)?);
            }
        }
        let credit = credits.join(" / ");
        for Solution { bits, scalar, time } in batch.solutions {
            if self.rows.contains_key(&bits) {
                return Err(format!("duplicate solution for LittleMonty{bits}").into());
            }
            let time = cell(time.as_deref().unwrap_or("—"))?;
            print!("LittleMonty{bits} ");
            super::run(bits, Some(&scalar)).map_err(|err| format!("LittleMonty{bits}: {err}"))?;
            let scalar = scalar.to_ascii_lowercase();
            self.rows.insert(
                bits,
                format!(
                    "| LittleMonty{bits} | `{scalar}` | {method} | {time} | {platform} | {credit} |"
                ),
            );
        }
        Ok(())
    }

    fn readme(&self, original: &str) -> Result<String> {
        let mut table = String::from(
            "| Curve | Scalar $d$ (big-endian hex) | Method | Solve time | Platform | Solved by |\n| --- | --- | --- | ---: | --- | --- |",
        );
        for row in self.rows.values() {
            table.push('\n');
            table.push_str(row);
        }
        let links = self
            .handles
            .iter()
            .map(|id| format!("[solver-{id}]: https://github.com/{id}"))
            .collect::<Vec<_>>()
            .join("\n");
        let readme = replace_block(original, "SOLUTIONS", &table)?;
        replace_block(&readme, "SOLVER LINKS", &links)
    }
}

// The caller sorts the records so authors can list solutions in completion order.
fn run_filename(solutions: &[Solution]) -> Result<String> {
    let (first, rest) = solutions
        .split_first()
        .ok_or("a batch needs at least one solution")?;
    let mut last = first.bits;
    for next in rest {
        if next.bits == last {
            return Err(format!("duplicate solution for LittleMonty{last}").into());
        }
        if next.bits.checked_sub(last) != Some(5) {
            return Err(format!(
                "gap after LittleMonty{last}: start a separate file for LittleMonty{}",
                next.bits
            )
            .into());
        }
        last = next.bits;
    }
    Ok(if rest.is_empty() {
        format!("{last:03}.json")
    } else {
        format!("{:03}-{last:03}.json", first.bits)
    })
}

// Treat submission metadata as text inside a Markdown table cell.
fn cell(text: &str) -> Result<String> {
    if text.trim().is_empty() || text.chars().any(char::is_control) {
        return Err("submission metadata must be nonempty, single-line text".into());
    }
    let mut escaped = String::new();
    for ch in text.chars() {
        if matches!(
            ch,
            '\\' | '|' | '[' | ']' | '<' | '>' | '&' | '_' | '*' | '`' | '~'
        ) {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    Ok(escaped)
}

fn replace_block(readme: &str, name: &str, body: &str) -> Result<String> {
    let begin = format!("<!-- BEGIN {name} -->");
    let end = format!("<!-- END {name} -->");
    let markers = || format!("README.md needs one ordered pair of {name} markers");
    let (before, rest) = readme.split_once(&begin).ok_or_else(markers)?;
    let (_, after) = rest.split_once(&end).ok_or_else(markers)?;
    if before.contains(&end) || rest.contains(&begin) || after.contains(&end) {
        return Err(markers().into());
    }
    let nl = if rest.starts_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let body = body.replace('\n', nl);
    Ok(format!("{before}{begin}{nl}{nl}{body}{nl}{nl}{end}{after}"))
}

pub fn run(mode: Option<&str>) -> Result<()> {
    let write = match mode {
        None | Some("--check") => false,
        Some("--write") => true,
        _ => return Err("usage: challenge solutions [--check|--write]".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut board = Scoreboard::default();
    let mut entries = fs::read_dir(root.join("solutions"))?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        if !path.extension().is_some_and(|ext| ext == "json") {
            if entry.file_name().as_encoded_bytes().starts_with(b".") {
                continue;
            }
            return Err(format!("{}: expected a .json solution batch", path.display()).into());
        }
        let json = fs::read(&path)?;
        board
            .add_batch(&path, &json)
            .map_err(|err| format!("{}: {err}", path.display()))?;
    }
    if board.rows.is_empty() {
        return Err("no submissions found in solutions/*.json".into());
    }
    let path = root.join("README.md");
    let original = fs::read_to_string(&path)?;
    let generated = board.readme(&original)?;
    if generated != original {
        if !write {
            return Err("README.md is stale. Run LITTLEMONTY_BITS=by5 cargo run --locked --example challenge -- solutions --write".into());
        }
        // Finish writing the complete README before replacing the contributor's copy.
        let temp = path.with_extension(format!("md.{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&temp)?;
        let written = file.write_all(generated.as_bytes());
        drop(file);
        if let Err(err) = written.and_then(|()| fs::rename(&temp, &path)) {
            let _ = fs::remove_file(temp);
            return Err(err.into());
        }
    }
    println!("Verified {} solutions.", board.rows.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batches_use_the_scalar_verifier_and_reject_duplicate_widths() {
        let bits = crate::WIDTHS[0];
        let zero = "00".repeat(bits.div_ceil(8));
        let batch = serde_json::to_vec(&serde_json::json!({
            "solvers": ["@solver"], "method": "test",
            "solutions": [{"bits": bits, "scalar": zero}]
        }))
        .unwrap();
        let mut board = Scoreboard::default();
        let name = format!("{bits:03}.json");
        let path = Path::new(&name);
        let err = board.add_batch(path, &batch).unwrap_err().to_string();
        assert!(err.contains("use the representative"), "{err}");
        assert!(board.rows.is_empty());
        board.rows.insert(bits, String::new());
        let err = board.add_batch(path, &batch).unwrap_err().to_string();
        assert!(err.contains("duplicate solution"), "{err}");
    }

    #[test]
    fn filenames_describe_the_whole_run() {
        let widths = |bits: &[usize]| {
            bits.iter()
                .map(|&bits| Solution {
                    bits,
                    scalar: String::new(),
                    time: None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run_filename(&widths(&[65])).unwrap(), "065.json");
        assert_eq!(
            run_filename(&widths(&[95, 100, 105])).unwrap(),
            "095-105.json"
        );
        for invalid in [&[][..], &[80, 90], &[80, 80]] {
            assert!(run_filename(&widths(invalid)).is_err());
        }
    }

    #[test]
    fn readme_edits_preserve_surrounding_text() {
        let original = "intro\r\n<!-- BEGIN TABLE -->\r\nold\r\n<!-- END TABLE -->\r\nnotes\r\n";
        let expected = original.replace("old", "\r\none\r\ntwo\r\n");
        assert_eq!(
            replace_block(original, "TABLE", "one\ntwo").unwrap(),
            expected
        );
        assert_eq!(
            replace_block(&expected, "TABLE", "one\ntwo").unwrap(),
            expected
        );
        assert!(replace_block(&original.repeat(2), "TABLE", "").is_err());
        assert!(replace_block(original, "MISSING", "").is_err());
        assert_eq!(cell("Q | [G]").unwrap(), r"Q \| \[G\]");
        assert!(cell("two\nrows").is_err());
    }
}
