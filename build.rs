#[path = "tools/records.rs"]
mod records;

use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    ffi::{OsStr, OsString},
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

const MAX_BITS: usize = 225;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=tools/records.rs");
    if env::var_os("CARGO_FEATURE_SUITE").is_none() {
        return Ok(());
    }
    println!("cargo::rerun-if-changed=curves.sage");
    for key in [
        "SAGE",
        "LITTLEMONTY_BITS",
        "LITTLEMONTY_PARAMS",
        "LITTLEMONTY_REGENERATE",
    ] {
        println!("cargo::rerun-if-env-changed={key}");
    }
    let spec = match env::var("LITTLEMONTY_BITS") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => "by10".into(),
        Err(err) => return Err(err.into()),
    };
    let sizes = requested_sizes(&spec)?;
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    let supplied = env::var_os("LITTLEMONTY_PARAMS");
    let regenerate = env::var_os("LITTLEMONTY_REGENERATE").as_deref() == Some(OsStr::new("1"));
    let path = supplied
        .as_deref()
        .map(PathBuf::from)
        .or_else(|| (!regenerate).then(|| PathBuf::from("littlemonty.tsv")));
    let cached = if let Some(path) = path {
        let path = path.canonicalize()?;
        println!("cargo::rerun-if-changed={}", path.display());
        Some(fs::read_to_string(path)?)
    } else {
        None
    };
    let generated;
    let mut rows = match &cached {
        Some(table) => records::parse(table)?,
        None => BTreeMap::new(),
    };
    let missing: BTreeSet<_> = sizes
        .iter()
        .copied()
        .filter(|n| !rows.contains_key(n))
        .collect();
    if let Some(first) = missing.first() {
        if supplied.is_some() {
            return Err(format!("missing {first}-bit record in LITTLEMONTY_PARAMS").into());
        }
        generated = sage_records(&out, &missing)?;
        let extra = records::parse(&generated)?;
        if extra.keys().ne(missing.iter()) {
            return Err("Sage returned unexpected field widths".into());
        }
        rows.extend(extra);
    }

    let mut table = String::from(records::HEADER);
    table.push('\n');
    let mut source = String::from("curves! {\n");
    for bits in sizes {
        let fields = &rows[&bits];
        writeln!(table, "{bits}\t{}", fields.join("\t"))?;
        let width = bits.next_multiple_of(64);
        let digits = width / 4;
        // The parser checks the discriminant bound at every width where it is attainable.
        let cm_bound_met = bits > 100;
        write!(source, "littlemonty{bits}(U{width}, {bits}, {cm_bound_met}")?;
        for field in fields {
            write!(source, ",\n    \"{field:0>digits$}\"")?;
        }
        writeln!(source, ");")?;
    }
    source.push_str("}\n");
    fs::write(out.join("littlemonty.tsv"), table)?;
    fs::write(out.join("littlemonty.rs"), source)?;
    Ok(())
}

fn requested_sizes(spec: &str) -> Result<BTreeSet<usize>, Box<dyn Error>> {
    if matches!(spec, "by5" | "by10") {
        let step = if spec == "by5" { 5 } else { 10 };
        return Ok((10..=MAX_BITS).step_by(step).collect());
    }
    let mut sizes = BTreeSet::new();
    for value in spec.split(',') {
        let bits: usize = value.trim().parse()?;
        if !(10..=MAX_BITS).contains(&bits) || !sizes.insert(bits) {
            return Err(format!(
                "expected distinct field widths from 10 through {MAX_BITS}, got {bits}"
            )
            .into());
        }
    }
    Ok(sizes)
}

fn sage_records(out: &Path, sizes: &BTreeSet<usize>) -> Result<String, Box<dyn Error>> {
    // Sage preparses .sage files beside the input. Keep its files in Cargo's output directory.
    let script = out.join("curves.sage");
    fs::copy("curves.sage", &script)?;
    let sage = env::var_os("SAGE").unwrap_or_else(|| OsString::from("sage"));
    let output = Command::new(&sage)
        .arg(script)
        .args(sizes.iter().map(usize::to_string))
        .output()
        .map_err(|err| io::Error::new(err.kind(), format!("could not run {sage:?}: {err}")))?;
    if !output.status.success() {
        return Err(format!(
            "Sage exited with {}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
