use crypto_bigint::U192;
use littlemonty160::{GENERATOR_U, MODULUS, SUBGROUP_ORDER, mul_u};

const fn scalar(n: U192) -> [u8; 20] {
    *n.to_be_bytes().as_slice().last_chunk().unwrap()
}

#[test]
fn pari_gp_ellmul_vectors() {
    // Full-point multiplication on ellinit([0,17194,0,1,0],p) in PARI/GP.
    for (d, expected) in [
        (1u8, "000000000000000000000000000000000000000000000004"),
        (2, "0000000030e390c33c186d3a54de405f06fff1b5cdf6998d"),
        (3, "00000000ba8aefe64b8d1f73191044be0a78e046a7266ce9"),
        (7, "00000000687b7149df43c8d30b8932016d714812b5370089"),
        (17, "00000000466391a1717f8ffd8864b89b40e170c55037f593"),
    ] {
        assert_eq!(
            mul_u(&GENERATOR_U, &scalar(d.into())),
            Some(U192::from_be_hex(expected))
        );
    }
}

#[test]
fn zero_order_and_sign() {
    let u = GENERATOR_U;
    let r = SUBGROUP_ORDER;
    assert_eq!(mul_u(&u, &[0; 20]), None);
    assert_eq!(mul_u(&u, &scalar(r)), None);
    assert_eq!(mul_u(&u, &scalar(r - U192::ONE)), Some(u));
    assert_eq!(mul_u(&u, &scalar(r + U192::ONE)), Some(u));
}

#[test]
fn order_two_and_noncanonical_input() {
    let zero = U192::ZERO;
    assert_eq!(mul_u(&zero, &[0; 20]), None);
    assert_eq!(mul_u(&zero, &scalar(U192::ONE)), Some(zero));
    assert_eq!(mul_u(&zero, &scalar(2u8.into())), None);
    // Doubling an order-four point also produces the finite coordinate zero.
    assert_eq!(mul_u(&U192::ONE, &scalar(2u8.into())), Some(zero));
    assert_eq!(mul_u(&MODULUS, &scalar(U192::ONE)), None);
    assert_eq!(mul_u(&(MODULUS + U192::ONE), &scalar(U192::ONE)), None);
    assert_eq!(mul_u(&(U192::ONE << 160), &scalar(U192::ONE)), None);
}

#[test]
fn full_width_pari_gp_vectors() {
    // Scalars 2^159 + 1 and 2^160 − 1 exercise the first and last ladder bits.
    const ALL_ONES_PRODUCT: Option<U192> = mul_u(&GENERATOR_U, &[0xff; 20]);
    let high_and_low = scalar((U192::ONE << 159) + U192::ONE);
    for (product, expected) in [
        (
            mul_u(&GENERATOR_U, &high_and_low),
            "0000000090cdb3531cfdecd00992aada2583485eaf5ad6f2",
        ),
        (
            ALL_ONES_PRODUCT,
            "000000002e8469dc9256b95f7e505b82c4606214ede9b1ad",
        ),
    ] {
        assert_eq!(product, Some(U192::from_be_hex(expected)));
    }
}

#[test]
fn twist_pari_gp_vector() {
    // Under t = −u the twist has equation w² = t³ − At² + t.
    // PARI/GP gives −t([17]Q) below for t(Q) = −3.
    assert_eq!(
        mul_u(&3u8.into(), &scalar(17u8.into())),
        Some(U192::from_be_hex(
            "00000000244391c227307073d249312353f39282c71eddbe"
        ))
    );
}
