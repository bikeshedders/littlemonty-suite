//! Generate the public u-coordinate or check a 20-byte big-endian scalar.
use base16ct::{HexDisplay, mixed};
use crypto_bigint::{JacobiSymbol, U192};
use littlemonty160::{A, FieldElement, GENERATOR_U, MODULUS, SUBGROUP_ORDER, mul_u};
use sha2::{Digest, Sha256};

const SEED: &[u8] = b"PoC||GTFO-LittleMonty160";
const CURVE_A: FieldElement = FieldElement::new(&U192::from_u32(A));
const COFACTOR: [u8; 20] = bytes_160(U192::from_u8(4));
const MAX_REPRESENTATIVE: U192 = SUBGROUP_ORDER.shr(1);

fn challenge_u() -> U192 {
    let mut digest = Sha256::digest(SEED);
    loop {
        let u = U192::from_be_slice_truncated(&digest[..20], 160);
        if u < MODULUS {
            let x = FieldElement::new(&u);
            let rhs = x * ((x + CURVE_A) * x + FieldElement::ONE);
            if matches!(rhs.jacobi_symbol(), JacobiSymbol::One)
                && let Some(cleared) = mul_u(&u, &COFACTOR)
            {
                return cleared;
            }
        }
        digest = Sha256::digest(digest);
    }
}

fn check_candidate(text: &str, target: &U192) -> Result<(), &'static str> {
    let mut scalar = [0u8; 20];
    if text.len() != 40 || mixed::decode(text, &mut scalar).is_err() {
        return Err("expected 40 hexadecimal digits");
    }
    let d = U192::from_be_slice_truncated(&scalar, 160);
    if d == U192::ZERO || d > MAX_REPRESENTATIVE {
        return Err("use the representative from 1 through (r - 1)/2");
    }
    if mul_u(&GENERATOR_U, &scalar).as_ref() != Some(target) {
        return Err("incorrect scalar");
    }
    Ok(())
}

const fn bytes_160(n: U192) -> [u8; 20] {
    // Skip the four leading padding bytes of the 192-bit arithmetic representation.
    *n.to_be_bytes().as_slice().last_chunk().unwrap()
}

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let candidate = args.next();
    if args.next().is_some() {
        return Err("expected at most one scalar");
    }
    let target = challenge_u();
    println!("{:x}", HexDisplay(&bytes_160(target)));
    if let Some(candidate) = candidate {
        check_candidate(&candidate, &target)?;
        println!("u([d]G) = u(Q)");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_point_matches_pari() {
        let u = challenge_u();
        assert_eq!(
            format!("{:x}", HexDisplay(&bytes_160(u))),
            "981dd0da11943cba3faa767c0280b09e34e736ae"
        );
        let r = bytes_160(SUBGROUP_ORDER);
        assert_eq!(mul_u(&u, &r), None);
    }

    #[test]
    fn canonical_scalar_for_generator() {
        let g = GENERATOR_U;
        assert_eq!(
            format!("{:x}", HexDisplay(&bytes_160(g))),
            "0000000000000000000000000000000000000004"
        );
        assert!(check_candidate(&format!("{:040x}", 1u8), &g).is_ok());
        let negative_one = bytes_160(SUBGROUP_ORDER - U192::ONE);
        assert_eq!(
            check_candidate(&format!("{:x}", HexDisplay(&negative_one)), &g),
            Err("use the representative from 1 through (r - 1)/2")
        );
        assert!(check_candidate(&format!("{:040x}", 0u8), &g).is_err());
        assert!(check_candidate(&format!("{:040x}", 2u8), &g).is_err());
        assert!(check_candidate("1", &g).is_err());
    }
}
