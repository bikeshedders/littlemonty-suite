//! Print challenge targets, check a scalar, or verify the submitted solution batches.

#[path = "../tools/challenge.rs"]
mod challenge;
#[path = "../tools/solutions.rs"]
mod solutions;

use base16ct::{HexDisplay, mixed};
use crypto_bigint::Uint;
use std::{env, error::Error};

// The build script supplies the same list of curves to the library and this example.
macro_rules! curves {
    ($($module:ident($uint:ident, $bits:literal, $($params:tt)*);)+) => {
        const WIDTHS: &[usize] = &[$($bits),+];

        fn run(bits: usize, candidate: Option<&str>) -> Result<(), Box<dyn Error>> {
            match bits {
                $($bits => {
                    use littlemonty_suite::$module::*;
                    let seed = concat!("PoC||GTFO-LittleMonty", stringify!($bits));
                    let target = challenge::derive(seed, FieldElement::new(&A), mul_u);
                    show(target, SUBGROUP_ORDER, candidate, |d| mul_u(&GENERATOR_U, d))
                },)+
                _ => Err(format!("LittleMonty{bits} is not in this build (enabled: {WIDTHS:?})").into()),
            }
        }
    };
}

include!(concat!(env!("OUT_DIR"), "/littlemonty.rs"));

fn show<const LIMBS: usize, const BYTES: usize>(
    target: Uint<LIMBS>,
    order: Uint<LIMBS>,
    candidate: Option<&str>,
    mul_generator: impl FnOnce(&[u8; BYTES]) -> Option<Uint<LIMBS>>,
) -> Result<(), Box<dyn Error>> {
    let bytes = target.to_be_bytes();
    let encoded = bytes.as_slice().last_chunk::<BYTES>().unwrap();
    println!("{:x}", HexDisplay(encoded));

    if let Some(text) = candidate {
        let scalar = decode_scalar(text, order)?;
        if mul_generator(&scalar) != Some(target) {
            return Err("incorrect scalar".into());
        }
        println!("u([d]G) = u(Q)");
    }
    Ok(())
}

fn decode_scalar<const LIMBS: usize, const BYTES: usize>(
    text: &str,
    order: Uint<LIMBS>,
) -> Result<[u8; BYTES], Box<dyn Error>> {
    let mut scalar = [0; BYTES];
    if text.len() != 2 * BYTES || mixed::decode(text, &mut scalar).is_err() {
        return Err(format!("expected {} hexadecimal digits", 2 * BYTES).into());
    }
    // Decode the entire submission so high padding bits cannot alias a smaller scalar.
    let d = Uint::from_be_slice_truncated(&scalar, Uint::<LIMBS>::BITS);
    if d == Uint::ZERO || d > order.shr(1) {
        return Err("use the representative from 1 through (r - 1)/2".into());
    }
    Ok(scalar)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    if let Some(width) = args.next() {
        let candidate = args.next();
        if args.next().is_some() {
            return Err("usage: challenge [BITS [SCALAR_HEX] | solutions --check|--write]".into());
        }
        if width == "solutions" {
            return solutions::run(candidate.as_deref());
        }
        return run(width.parse()?, candidate.as_deref());
    }

    for &bits in WIDTHS {
        print!("LittleMonty{bits} ");
        run(bits, None)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crypto_bigint::U64;

    #[test]
    fn littlemonty10_scalar_encoding() {
        let decode = |text| decode_scalar::<{ U64::LIMBS }, 2>(text, U64::from_u8(241));
        assert_eq!(decode("0001").unwrap(), [0, 1]);
        assert_eq!(decode("0078").unwrap(), [0, 120]);
        assert_eq!(decode("000F").unwrap(), [0, 15]);
        for invalid in ["1", "01", "000001", "00xz", "0000", "0079", "0401"] {
            assert!(decode(invalid).is_err(), "{invalid}");
        }
    }
}
