#![no_std]
#![doc = include_str!("../README.md")]

#[cfg(feature = "suite")]
pub mod suite;
#[cfg(feature = "suite")]
#[doc(inline)]
pub use suite::*;

use crypto_bigint::{
    Choice, Limb, Uint,
    modular::{ConstMontyForm, ConstMontyParams},
};

/// Multiply a Montgomery u-coordinate on v² = u³ + A u² + u over an odd prime field.
///
/// Supply `a24 = (A − 2)/4` in the field, with A² ≠ 4. The ladder processes all
/// `8 * BYTES` bits of the unsigned big-endian scalar as supplied. A partial
/// leading byte can be padded with zeros. The empty scalar represents zero.
/// Returns `None` for a noncanonical coordinate or the point at infinity.
/// Finite coordinates on the quadratic twist are supported as well.
/// The ladder uses conditional swaps and a fixed-schedule inversion. The returned
/// `Option` exposes whether the result is a valid finite coordinate.
///
/// ```
/// use crypto_bigint::{U64, const_monty_params, modular::ConstMontyForm};
/// use littlemonty_suite::montgomery_ladder;
///
/// // A 10-bit example with p = 1019, A = 182 and generator u = 5.
/// const_monty_params!(P1019, U64, "00000000000003fb");
/// type F = ConstMontyForm<P1019, { U64::LIMBS }>;
/// const A24: F = F::new(&U64::from_u32((182 - 2) / 4));
/// const X: Option<U64> = montgomery_ladder(&A24, &U64::from_u8(5), &[0x02, 0x01]);
/// assert_eq!(X, Some(U64::from_u8(56))); // u([513]G)
/// assert_eq!(montgomery_ladder(&A24, &U64::from_u8(5), &[]), None);
/// ```
pub const fn montgomery_ladder<
    M: ConstMontyParams<LIMBS>,
    const LIMBS: usize,
    const BYTES: usize,
>(
    a24: &ConstMontyForm<M, LIMBS>,
    u: &Uint<LIMBS>,
    scalar: &[u8; BYTES],
) -> Option<Uint<LIMBS>> {
    let (_, borrow) = u.borrowing_sub(M::PARAMS.modulus().as_ref(), Limb::ZERO);
    let canonical = borrow.lsb_to_choice(); // u < p
    let x1 = ConstMontyForm::new(u);
    let (mut x2, mut z2) = (ConstMontyForm::ONE, ConstMontyForm::ZERO);
    let (mut x3, mut z3) = (x1, ConstMontyForm::ONE);
    let mut last_bit = Choice::FALSE;
    let mut bytes = scalar.as_slice();
    while let Some((&byte, rest)) = bytes.split_first() {
        bytes = rest;
        let mut shift = 8;
        while shift > 0 {
            shift -= 1;
            let bit = Choice::from_u8_lsb(byte >> shift);
            let swap = last_bit.xor(bit);
            x2.swap_if(&mut x3, swap);
            z2.swap_if(&mut z3, swap);
            last_bit = bit;

            let a = x2.add(&z2);
            let aa = a.square();
            let b = x2.sub(&z2);
            let bb = b.square();
            let e = aa.sub(&bb);
            let da = x3.sub(&z3).mul(&a);
            let cb = x3.add(&z3).mul(&b);
            x3 = da.add(&cb).square();
            z3 = da.sub(&cb).square().mul(&x1);
            x2 = aa.mul(&bb);
            z2 = a24.mul(&e).add(&aa).mul(&e);
        }
    }

    let x = x2.select(&x3, last_bit);
    let z = z2.select(&z3, last_bit);

    // Differential addition degenerates at (0,0). Its odd multiples are (0,0)
    // and its even multiples are infinity.
    let nonzero = u.is_nonzero();
    let x = ConstMontyForm::ZERO.select(&x, nonzero);
    let z = ConstMontyForm::ONE.select(&z, nonzero);
    let valid = canonical.and(nonzero.or(last_bit));
    match z.invert().filter_by(valid).into_option_copied() {
        Some(inv_z) => Some(x.mul(&inv_z).retrieve()),
        None => None,
    }
}
