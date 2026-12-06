//! Render the checked-in field parameters as Markdown or lossless JSON.

#[path = "../tools/records.rs"]
mod records;

use crypto_bigint::{U64, U256};
use records::Records;
use std::{
    env,
    error::Error,
    fs,
    io::{self, Write},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let format = args.next();
    let input = args.next().map(fs::read_to_string).transpose()?;
    let rows = records::parse(
        input
            .as_deref()
            .unwrap_or(include_str!("../littlemonty.tsv")),
    )?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    match (format.as_deref(), args.next()) {
        (Some("markdown"), None) => markdown(&rows, &mut out)?,
        (Some("json"), None) => json(&rows, &mut out)?,
        _ => return Err("usage: cargo run --example export -- markdown|json [PARAMS.tsv]".into()),
    }
    Ok(out.flush()?)
}

fn markdown(rows: &Records<'_>, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    writeln!(
        out,
        r#"# The LittleMonty suite

Pick a row and find the smaller positive scalar `d` for which $u([d]G)$ equals the challenge coordinate. Each row defines a Montgomery curve $v^2=u^3+Au^2+u$ over $p=2^b-c$. The curve order is $4r$, the twist order is $2(p+1)-4r$, and the generator uses the even $v$.

The field width $b$, prime offset $c$, coefficient $A$, and generator $u(G)$ are decimal. The subgroup order $r$ and challenge $u(Q)$ are hexadecimal. Challenge coordinates use exactly $\lceil b/8\rceil$ big-endian bytes. [The generation recipe and submission convention are in the README][recipe].

| Curve | $c$ | $A$ | $u(G)$ | Subgroup order $r$ (hex) | Challenge $u(Q)$ (hex) |
| --- | ---: | ---: | ---: | --- | --- |"#
    )?;
    for (&bits, &[p, a, r, _, u, _, _, _, _, target]) in rows {
        let p = U256::from_be_hex(&format!("{p:0>64}"));
        let max = U256::MAX.shr(U256::BITS - bits as u32);
        let gap = max.wrapping_sub(&p).wrapping_add(&U256::ONE);
        let c: U64 = gap
            .resize_checked()
            .into_option()
            .ok_or("prime offset exceeds 64 bits")?;
        let c = u64::from(c);
        let a = u64::from_str_radix(a, 16)?;
        let u = u64::from_str_radix(u, 16)?;
        let digits = 2 * bits.div_ceil(8);
        writeln!(
            out,
            "| LittleMonty{bits} | {c} | {a} | {u} | `{r}` | `{target:0>digits$}` |"
        )?;
    }
    writeln!(
        out,
        r#"
In the [JSON export][json] and [Sage parameter records][tsv], `u` and `v` give the generator, `target` gives $u(Q)$, and `twist_r` is the twist subgroup order. `abs_D` is the absolute CM discriminant. `k` and `twist_k` are the embedding degrees of the curve and twist. Regenerate this table with `cargo run --quiet --example export -- markdown > SUITE.md`.

[recipe]: README.md#the-littlemonty-suite
[json]: littlemonty.json
[tsv]: littlemonty.tsv"#
    )?;
    Ok(())
}

fn json(rows: &Records<'_>, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "[")?;
    let mut rows = rows.iter().peekable();
    while let Some((bits, fields)) = rows.next() {
        write!(out, "  {{\n    \"bits\": {bits}")?;
        // All field values are validated hexadecimal strings.
        for (name, value) in records::HEADER.split('\t').skip(1).zip(fields) {
            write!(out, ",\n    \"{name}\": \"{value}\"")?;
        }
        let comma = if rows.peek().is_some() { "," } else { "" };
        writeln!(out, "\n  }}{comma}")?;
    }
    writeln!(out, "]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_exports_match_the_parameter_table() {
        let rows = records::parse(include_str!("../littlemonty.tsv")).unwrap();
        let mut output = Vec::new();
        markdown(&rows, &mut output).unwrap();
        assert_eq!(output, include_bytes!("../SUITE.md").as_slice());
        output.clear();
        json(&rows, &mut output).unwrap();
        assert_eq!(output, include_bytes!("../littlemonty.json").as_slice());
    }
}
