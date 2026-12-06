use crypto_bigint::{U64, U256, const_monty_params, modular::ConstMontyForm};
use littlemonty_suite::montgomery_ladder;

#[test]
fn littlemonty10_pari_gp_vectors() {
    const_monty_params!(P1019, U64, "00000000000003fb");
    type F = ConstMontyForm<P1019, { U64::LIMBS }>;
    const A24: F = F::new(&U64::from_u8((182 - 2) / 4));
    const G: U64 = U64::from_u8(5);

    // Full-point ellmul on y² = x³ + 182x² + x with G = (5, 596).
    for (d, u) in [
        (1u16, 5u16),
        (2, 972),
        (3, 958),
        (7, 513),
        (17, 767),
        (0x8001, 513),
    ] {
        assert_eq!(
            montgomery_ladder(&A24, &G, &d.to_be_bytes()),
            Some(u.into())
        );
    }
    const ALL_ONES: Option<U64> = montgomery_ladder(&A24, &G, &[0xff; 2]);
    assert_eq!(ALL_ONES, Some(767u16.into()));

    // On the twist y² = x³ − 182x² + x, PARI/GP gives −x([17]P) = 900 for x(P) = −3.
    assert_eq!(
        montgomery_ladder(&A24, &U64::from_u8(3), &[17]),
        Some(900u16.into())
    );
}

#[test]
fn curve25519_rfc7748_vector() {
    const_monty_params!(
        P25519,
        U256,
        "7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffed"
    );
    type F = ConstMontyForm<P25519, { U256::LIMBS }>;
    const A24: F = F::new(&U256::from_u32((486_662 - 2) / 4));

    // RFC 7748 §5.2 starts with k = u = 9. X25519 decodes k as 2^254 + 8.
    let mut scalar = [0; 32];
    scalar[0] = 0x40;
    scalar[31] = 8;
    assert_eq!(
        montgomery_ladder(&A24, &U256::from_u8(9), &scalar),
        Some(U256::from_le_hex(
            "422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079"
        ))
    );
}
