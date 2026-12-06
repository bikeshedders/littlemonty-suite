//! Derive a public challenge coordinate from its seed using the selected curve's ladder.

use crypto_bigint::{
    JacobiSymbol, Uint,
    modular::{ConstMontyForm, ConstMontyParams},
};
use sha2::{Digest, Sha256};

pub fn derive<M: ConstMontyParams<LIMBS>, const LIMBS: usize, const BYTES: usize>(
    seed: &str,
    a: ConstMontyForm<M, LIMBS>,
    mul_u: fn(&Uint<LIMBS>, &[u8; BYTES]) -> Option<Uint<LIMBS>>,
) -> Uint<LIMBS> {
    let p = ConstMontyForm::<M, LIMBS>::MODULUS.as_ref();
    let octet_bits = (8 * BYTES) as u32;
    let padding = octet_bits - p.bit_width();
    let mut four = [0; BYTES];
    four[BYTES - 1] = 4;
    let mut digest = Sha256::digest(seed.as_bytes());
    loop {
        // Take the leftmost field-width bits, including at non-byte-aligned widths.
        let u = Uint::from_be_slice_truncated(&digest[..BYTES], octet_bits).shr(padding);
        let x = ConstMontyForm::new(&u);
        let rhs = x * ((x + a) * x + ConstMontyForm::ONE);
        if u < *p
            && matches!(rhs.jacobi_symbol(), JacobiSymbol::One)
            && let Some(target) = mul_u(&u, &four)
        {
            return target;
        }
        digest = Sha256::digest(digest);
    }
}
