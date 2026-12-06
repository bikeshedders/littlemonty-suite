# LittleMonty160

LittleMonty160 is a 160-bit Montgomery curve for the [**ECDLP PoC||GTFO** challenge][poc-gtfo]. Its prime subgroup is close to $2^{158}$, for about $2^{79}$ group operations of generic classical discrete-log work. Finding the private scalar is the point of this exercise. **Keep real keys off this curve.**

The `littlemonty160` crate contains the public Montgomery ladder, challenge verifier, and parameter generator. You can [reproduce the numbers from a checkout][reproduce].

## Picking a prime

Start at $2^{160}$ and walk down to the first prime congruent to 3 modulo 4. That gives **$p = 2^{160} - 57$**. The largest prime below the same power of two is actually $2^{160}-47$, which is 1 modulo 4. I picked the 3-mod-4 branch for two reasons. [RFC 7748 allows cofactor four on both the curve and the twist][curve-search], and a square root of any nonzero quadratic residue $z$ is $z^{(p+1)/4}$. The small offset also gives a convenient reduction identity, $2^{160} \equiv 57 \pmod p$. [RFC 7748 takes the field prime as input][curve-criteria]. The rule for picking this particular prime belongs to LittleMonty.

Why 160? [Certicom's prime-field ECCp-109 fell in 2002][eccp-109]. ANSSI's March 2026 guide [still lists ECCp-131 as unsolved][eccp-131]. Certicom even [put a 163-bit prime-field target on the board][certicom-challenges]. For a data point outside the Certicom series, researchers [solved a 114-bit instance on a Barreto–Naehrig curve][bn-114]. A record on a different curve or different hardware doesn't give us a price quote.

| Field size | Largest prime below the power of two congruent to 3 mod 4 | Generic work with cofactor 4 |
| --- | --- | --- |
| 144 bits | $2^{144}-369$ | about $2^{71}$ group operations |
| **160 bits** | **$2^{160}-57$** | **about $2^{79}$ group operations** |

The extra two bytes buy roughly **256 times** as much generic work. Those estimates describe group operations, not elapsed time. A sufficiently large computation or a new algorithm can change which challenges are practical.

## Curve and generator

Over $\mathbb{F}_p$, use the Montgomery equation **$v^2 = u^3 + 17194u^2 + u$**. The point at infinity is the identity.

| Parameter | Value |
| --- | --- |
| Field prime $p$ | `1461501637330902918203684832716283019655932542919` |
| Curve subgroup prime $r$ | `365375409332725729550921683626742238318414931419` |
| Twist subgroup prime $r'$ | `365375409332725729550920732731399271509551340041` |
| Curve and twist cardinalities | $4r$ and $4r'$ |
| Generator $G=(u,v)$ | `(4, 321517715545296272735753942851939253924393512836)` |
| Frobenius trace $t=p+1-4r$ | `-1901790685933617727182756` |
| Fundamental CM discriminant $D$ | `-557299684054937863282255990874879266739776604035` |
| Embedding degrees of curve and twist | $r-1$ and $(r'-1)/2$, respectively |

Following [the CFRG's coefficient search for this class of primes][curve-search], try $A=6,10,14,\ldots$ in order. Require both cardinalities to be four times a prime and check the trace, embedding-degree and CM discriminant conditions. The first qualifying coefficient is **17194**, after 4,297 earlier candidates. The trace lies outside $\{0,1\}$, both embedding degrees exceed their respective $(r-1)/100$ bounds, and $|D|>2^{100}$. For the generator, [take the smallest positive $u$ in the prime subgroup][base-point]. Here $u=1,3$ do not lift to points, $u=2$ lifts to points of order $2r$, and $u=4$ lifts to points of order $r$. LittleMonty uses the even $v$ to fix the generator's sign.

## ECDLP PoC||GTFO

Here is the Montgomery $u$-coordinate of the public challenge point, encoded as 20 big-endian bytes in hex.

```text
981dd0da11943cba3faa767c0280b09e34e736ae
```

**Find the integer $1 \le d \le (r-1)/2$ for which $u(dG)$ equals that number.** A Montgomery ladder gives the same coordinate for $dG$ and $(r-d)G$. Requiring the smaller representative leaves exactly one answer. Encode it as 40 hexadecimal digits, most significant first.

1. Hash the ASCII bytes `PoC||GTFO-LittleMonty160` with SHA-256. Interpret the first 20 digest bytes as an unsigned big-endian $u$.
2. Require $u<p$ and $u^3+17194u^2+u$ to be a nonzero quadratic residue modulo $p$. Lift to either point $R$ with that coordinate and compute $Q=4R$ to clear the cofactor.
3. If either check fails or $Q$ is the identity, hash all 32 raw bytes of the current digest and retry. Output $u(Q)$. The two possible lifts of $R$ give the same output.

The very first digest works. Its first 20 bytes are `fe541d9d3e1f50f2360ff5533c9f75273a124008`. The public recipe chooses a coordinate directly, so it supplies no known multiplier relative to $G$.

## Reproducing the numbers

```sh
cargo run --locked --quiet --example challenge
cargo run --locked --quiet --example challenge -- "$d"
cargo test --locked --all-targets
```

The library runs [the differential Montgomery ladder from RFC 7748][ladder] for 160 steps. Field elements use [`crypto-bigint`’s `ConstMontyForm` with the prime fixed at compile time][monty-form]. The doubling step computes $Z_2 = E(AA + a_{24}E)$.[^1] You can call `mul_u` in a `const` initializer when the coordinate and scalar are known at compile time. The backing integer is `U192`. Each coordinate fits in 160 bits and encodes as exactly 20 big-endian bytes.

The ladder uses every scalar bit as supplied, including the top and bottom bits. Each step uses conditional swaps, and the final inversion uses `ConstMontyForm::invert`. The returned `Option` distinguishes a finite $u=0$ from the point at infinity. The library is `no_std` and uses stack-allocated arithmetic.

To regenerate the parameters from the bit length, install PARI/GP with its SEA data (`pari-gp` and `pari-seadata` on Debian) and run the generator.

```sh
cargo run --locked --release --example generate
```

The Rust driver searches the coefficients in order. PARI/GP counts the points, proves primality of the two subgroup orders, computes the fundamental discriminant and embedding degrees, and checks the generator. Only this regeneration step needs PARI/GP. The challenge and submission verifier run entirely in Rust.

[^1]: Here $a_{24}=(A-2)/4=4298$ and $E=AA-BB$. If you’re reading along in `curve25519-dalek`, [dalek adds the multiple of $E$ to $BB$][dalek-doubling]. Since $AA=BB+E$, the same expression on LittleMonty is $BB+4299E$. Dalek’s API and field arithmetic are specific to Curve25519.

[poc-gtfo]: https://gist.github.com/tarcieri/5861d8510b54b88967a97dd1f3122fe8
[reproduce]: #reproducing-the-numbers
[curve-search]: https://www.rfc-editor.org/rfc/rfc7748.html#appendix-A.2
[curve-criteria]: https://www.rfc-editor.org/rfc/rfc7748.html#appendix-A
[eccp-109]: https://www.certicom.com/en/about/news/release/2002/certicom-announces-elliptic-curve-cryptosystem--ecc--challenge-w
[eccp-131]: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-mecanismes-crypto-3.00.pdf#page=71
[certicom-challenges]: https://www.certicom.com/content/dam/certicom/images/pdfs/cert_ecc_challenge.pdf#page=24
[bn-114]: https://okayama.elsevierpure.com/en/publications/solving-114-bit-ecdlp-for-barreto-naehrig-curve/
[base-point]: https://www.rfc-editor.org/rfc/rfc7748.html#appendix-A.3
[ladder]: https://www.rfc-editor.org/rfc/rfc7748.html#section-5
[monty-form]: https://docs.rs/crypto-bigint/0.7.11/crypto_bigint/modular/struct.ConstMontyForm.html
[dalek-doubling]: https://github.com/dalek-cryptography/curve25519-dalek/blob/594808680c06ea424b897dafab0251ba48b3c7d1/curve25519-dalek/src/montgomery.rs#L435-L459
