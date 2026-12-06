//! Read the tab-separated records produced by Sage, using only the standard library.

use std::{collections::BTreeMap, error::Error};

pub const HEADER: &str = "bits\tp\tA\tr\ttwist_r\tu\tv\tabs_D\tk\ttwist_k\ttarget";
pub type Records<'a> = BTreeMap<usize, [&'a str; 10]>;

pub fn parse(table: &str) -> Result<Records<'_>, Box<dyn Error>> {
    let mut lines = table.lines();
    if lines.next() != Some(HEADER) {
        return Err("unrecognized LittleMonty parameter header".into());
    }
    let mut records = BTreeMap::new();
    for line in lines {
        let (bits, fields) = line.split_once('\t').ok_or("missing parameter columns")?;
        let bits: usize = bits.parse()?;
        // Earlier parameter files can contain unused widths up to 256.
        if !(10..=256).contains(&bits)
            || records
                .last_key_value()
                .is_some_and(|(&last, _)| bits <= last)
        {
            return Err(format!("invalid or out-of-order field width: {bits}").into());
        }
        let fields: [&str; 10] = fields
            .split('\t')
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| format!("expected ten parameters for {bits} bits"))?;
        let digits = bits.next_multiple_of(64) / 4;
        for value in fields {
            if value.is_empty()
                || value.len() > digits
                || (value.len() > 1 && value.starts_with('0'))
                || !value.bytes().all(|c| c.is_ascii_hexdigit())
            {
                return Err(
                    format!("invalid hexadecimal integer in {bits}-bit record: {value}").into(),
                );
            }
        }
        let [p, _, _, _, _, _, d, _, _, _] = fields;
        if hex_bits(p) != bits {
            return Err(format!("incorrect field width in {bits}-bit record").into());
        }
        let d_bits = hex_bits(d);
        let cm_bound_met = d_bits > 100 && d != format!("{:x}", 1u128 << 100);
        if d_bits > bits || (bits > 100 && !cm_bound_met) {
            return Err(
                format!("CM discriminant outside the required bounds at {bits} bits").into(),
            );
        }
        records.insert(bits, fields);
    }
    Ok(records)
}

fn hex_bits(value: &str) -> usize {
    let digit = char::from(value.as_bytes()[0]).to_digit(16).unwrap();
    (value.len() - 1) * 4 + (u32::BITS - digit.leading_zeros()) as usize
}
