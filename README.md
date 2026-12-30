# The LittleMonty Suite

<img src="littlemonty.png" width="256" height="256" alt="Little Monty holding a Montgomery curve-shaped lollipop">

A suite of tiny to medium-sized Montgomery curves for ECDLP-solving challenges,
similar to the RSA challenges. LittleMonty [adapts the CFRG's curve selection
procedure to each field width][selection].

[Pick a curve from the full challenge table][suite-table] or [see which challenges have been solved][solved]. There are 44 of them, from LittleMonty10 through LittleMonty225 in five-bit increments. **Keep real keys off this whole family.**

The `littlemonty-suite` crate gives each selected curve its own module. For
example, `littlemonty_suite::littlemonty10` provides the field prime, curve
coefficient, subgroup orders, generator, `CHALLENGE_U`, and a `const fn mul_u`.
The default build includes 22 curves, one every 10 bits from 10 through 220. Set
`LITTLEMONTY_BITS` to `by5` or a comma-separated list to change the selection.
Use `--no-default-features` for the generic Montgomery ladder alone.

```sh
LITTLEMONTY_BITS=10 cargo test --release             # just LittleMonty10
cargo build --release                                # by10, 22 curves through 220
LITTLEMONTY_BITS=by5 cargo test --release --all-targets  # all 44 curves
```

The [TSV produced by Sage][suite-tsv] is the source for the Rust modules, [the Markdown table][suite-table], and [the JSON export][suite-json]. The first column, `bits`, is decimal. The other columns are hexadecimal integers. JSON stores those integers as strings to preserve every bit. Rebuild both exports after editing the TSV.

```sh
cargo run --quiet --example export -- markdown > SUITE.md
cargo run --quiet --example export -- json > littlemonty.json
```

Both formats accept an optional input path. For example, `cargo run --quiet --example export -- json my-curves.tsv` exports just the records in that file.

With SageMath and [PARI’s SEA data for point counting][sea-data] installed, you can regenerate the entire suite and compare it byte for byte with the committed copy.

```sh
sage curves.sage by5 > regenerated.tsv && diff -u littlemonty.tsv regenerated.tsv
```

Each field width has its own deterministic search. For a quick spot check, `sage curves.sage 10 15` prints just those two rows and the header. The [generator][suite-search] flushes a row as soon as it finishes. Cargo can also run `sage` from `PATH`, or the executable named by `SAGE`. Request an unlisted width from 10 through 225 to generate just the missing rows, or set `LITTLEMONTY_REGENERATE=1` to regenerate every requested width. Cargo writes the selected parameters and Rust source into `OUT_DIR`. Set `LITTLEMONTY_PARAMS` to an explicit TSV to build entirely from that file.

The `generate` example prints the TSV used by that build. To reproduce a single
row from scratch, run `LITTLEMONTY_REGENERATE=1 LITTLEMONTY_BITS=10 cargo run --quiet --example generate`.

## Curve selection

### Picking a prime

[RFC 7748 takes the field prime as input][curve-criteria]. LittleMonty starts
one step earlier. Given a field width $b$, try $p=2^b-c$ for $c=1,5,9,\ldots$
in that order, skipping composites. Every candidate is $3 \pmod 4$. For these
primes, [four is the minimum cofactor for both the curve and its quadratic
twist][curve-search], and a nonzero square $z$ has the square root
$z^{(p+1)/4}$ in $\mathbb{F}_p$.
Starting close to a power of two also gives the reduction identity
$2^b \equiv c \pmod p$ with a small $c$.

### Choosing the curve and its twist

Over $\mathbb{F}_p$, use the Montgomery equation $v^2=u^3+Au^2+u$. Try
$A=6,10,14,\ldots$ in order, so the ladder constant $(A-2)/4$ starts at one
and increases by one. If the curve has $N$ points including the point at
infinity, its twist has $N'=2(p+1)-N$. Take the first $A$ for which $N=4r$
and $N'=4r'$ with both $r$ and $r'$ proven prime by Sage. The challenge lives
in the subgroup of order $r$, so [the expected work for Pollard rho][rho]
scales as $\sqrt r$, roughly $2^{(b-2)/2}$ group operations.

Apply [the CFRG's remaining checks][curve-criteria] to that curve. If any
required check fails, move to the next field prime and restart at $A=6$.

- The Frobenius trace $t=p+1-N$ must lie outside $\{0,1\}$ to exclude
  supersingular curves and curves of order $p$.
- The embedding degree $k$, the smallest positive integer for which
  $p^k \equiv 1 \pmod r$, must exceed $(r-1)/100$. This sets a lower bound
  on the field extension degree for a pairing-based reduction. LittleMonty
  applies the same test to the twist using $r'$ and its own embedding degree.
- Let $D$ be the [fundamental discriminant of the CM field][cm-discriminant]
  $\mathbb{Q}(\sqrt{t^2-4p})$. For fields wider than 100 bits, require
  $|D|>2^{100}$.

**The curves through 100 bits have one explicit exception.** Here $4\mid t$,
so $m=(t/2)^2-p$ is $1 \pmod 4$. Hasse's bound gives $-p\le m<0$.
Removing square factors from $m$ gives $D$, so $|D|\le p$. The absolute
bound is therefore unattainable at these widths. Every module exposes
`ABS_CM_DISCRIMINANT` and `CM_BOUND_MET`.

### Picking a generator

Following [the CFRG's base-point rule][base-point], try $u=1,2,3,\ldots$.
When $u^3+Au^2+u$ is a square, take the root whose representative
$0\le v<p$ is even. Keep the first resulting point $G=(u,v)$ for which
$rG$ is the point at infinity. Since $G$ is finite and $r$ is prime, $G$
has order $r$.

Try `sage curves.sage 10` for a small worked example. The field prime is
$1019=2^{10}-5$, and the first qualifying coefficient is $A=182$. The curve
has $964=4\cdot241$ points and its twist has $1076=4\cdot269$. The first
generator in the search is $G=(5,596)$.

## Deriving the challenge point

Each [PoC||GTFO challenge][poc-gtfo] starts from a public string. Hashing
to a coordinate makes the target reproducible without supplying its discrete
logarithm relative to $G$.

1. Hash the ASCII string `PoC||GTFO-LittleMonty` followed immediately by the
   decimal field width $b$. Interpret the **leftmost $b$ bits** of the SHA-256
   digest as an unsigned big-endian coordinate $u$.
2. Require $u<p$ and $u^3+Au^2+u$ to be a nonzero square modulo $p$. Lift
   $u$ to either curve point $R$ and compute $Q=4R$ to clear the cofactor.
   If either check fails or $Q$ is the point at infinity, hash all 32 raw
   bytes of the current digest and take the next $u$ from the new digest.
3. Publish $u(Q)$. Both choices of $R$ give the same coordinate. For
   LittleMonty10 the encoded target is `03c0`.

Find $1\le d\le (r-1)/2$ such that $u(dG)=u(Q)$. The bound selects the
smaller of the two scalars $d$ and $r-d$ with that coordinate. Encode
coordinates and submissions as exactly $\lceil b/8\rceil$ big-endian bytes.

Run `cargo run --quiet --example challenge` to derive and print every target
in your build. Pass a field width to print just that target, then optionally
pass a hex-encoded scalar to check a submission.

```console
$ cargo run --quiet --example challenge -- 10
03c0
```

## Solved challenges

<!-- BEGIN SOLUTION PROGRESS -->

![19 of 44 LittleMonty challenges solved. The goal is LittleMonty225. LittleMonty105 is the next open challenge.](solutions.svg)

<!-- END SOLUTION PROGRESS -->

To submit solutions, open a pull request with one or more JSON files under
[`solutions/`][batches]. Name each file for the first and last curve in a run
of consecutive five-bit widths, padded to three digits. [`010-030.json`][batch-solve]
contains five solutions. [`065.json`][single-solve] contains one. If you solve
LittleMonty80 and LittleMonty90, submit `080.json` and `090.json` in the same PR.

Each file shares one method and a list of solvers in credit order. Use `@handle`
for a GitHub profile or a plain display name. Each result needs the field
width (`bits`) and the fixed-width big-endian hex `scalar`. You can also record
the `platform` for the batch and the `time` for each solve, including its unit.

Run this from the checkout, then include your JSON files, the updated README,
and `solutions.svg` in the same pull request.

```sh
LITTLEMONTY_BITS=by5 cargo run --locked --example challenge -- solutions --write
```

Every pull request runs the same command with `--check`. It verifies all
submitted scalars, checks that each curve appears once, and compares the
thermometer, table, and solver links with the checked-in copies. Each verified
challenge raises the liquid and swells the bulb. The glass bursts when every
challenge is solved. You can also
[discuss a solve in the solutions thread][submissions].

<details>
<summary>Show the verified scalars, methods, and solver credits</summary>

<!-- BEGIN SOLUTIONS -->

| Curve | Scalar $d$ (big-endian hex) | Method | Solve time | Platform | Solved by |
| --- | --- | --- | ---: | --- | --- |
| LittleMonty10 | `0066` | Baby-step/giant-step | 0.62 ms | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty15 | `0e11` | Baby-step/giant-step | 0.12 ms | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty20 | `01122c` | Baby-step/giant-step | 0.26 ms | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty25 | `002d8f50` | Baby-step/giant-step | 0.87 ms | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty30 | `031e1e2d` | Baby-step/giant-step | 6.5 ms | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty35 | `00e677f082` | Pollard rho | 65 ms | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty40 | `1a8596bb2f` | Pollard rho | 0.66 s | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty45 | `0022f3a4275a` | Pollard rho | 1.8 s | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty50 | `00685fc2364e77` | Pollard rho | 10 s | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty55 | `0dcc5f02dbd612` | Pollard rho | 86 s | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty60 | `0135fe65af56d580` | Pollard rho with negation | 8.23 s | AMD EPYC 9V74 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty65 | `003f1aad3a061a6216` | Parallel Pollard rho | 413.76 s | Apple M3 Max GPU (Metal) | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty70 | `078e93da4eeaba8cd5` | Parallel Pollard rho | 887.74 s | Apple M3 Max GPU (Metal) | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty75 | `0070dfe551209c2c0c3d` | Parallel Pollard rho | 3590.79 s | Apple M3 Max GPU (Metal) | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty80 | `1f8658bf26426c1dd67b` | Parallel Pollard rho | 4749.77 s | Apple M5 Ultra GPU (Metal) | [@str4d][solver-str4d] / Codex |
| LittleMonty85 | `016edfa3cb73af9866f7ec` | Parallel Pollard rho | 10417.76 s | Apple M5 Ultra GPU (Metal) | [@str4d][solver-str4d] / Codex |
| LittleMonty90 | `007ea49a970052039533fa9a` | Parallel Pollard rho | 15270.78 s | Intel Xeon Gold 6334 CPU 3.6GHz x 2 | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty95 | `05b6b3988af17db69f17b8ef` | Parallel Pollard rho | 394914.82 s | 2 × Intel(R) Xeon(R) Gold 6334 CPU @ 3.60GHz (32 threads) | [@tarcieri][solver-tarcieri] / Codex |
| LittleMonty100 | `0144a1c345c84444bf8c80226b` | Undisclosed | — | — | [@grittygrease][solver-grittygrease] |

<!-- END SOLUTIONS -->

The December 6, 2026 run for LittleMonty10 through LittleMonty55 used
[SageMath 10.9’s `Q.log(G)`][sage-log] on a lift of each published target.
PARI/GP 2.17.4 handled those logarithms,
[switching from baby-step/giant-step to Pollard rho at subgroup order $2^{32}$][pari-dlog].
Those times are wall time for one `Q.log(G)` call per row on an AMD EPYC 9V74.

LittleMonty60 used [Isogeny Labs’ native Pollard rho implementation][native-rho]
on one thread of the same CPU with seed 1. The change of coordinates
$x=u+A/3$, $y=v$ carries $G$ and $Q$ to short Weierstrass form and preserves
their discrete logarithm. The run used the smaller $y$ for the target lift.

For LittleMonty65, [Isogeny Labs’ Metal backend][metal-rho] ran 2,048 parallel
walks on an Apple M3 Max GPU. A Rust driver collected distinguished points
and recovered the scalar from a collision. At the last progress report, 407 s
in, the run had averaged 13.15 million walk steps per second.

The Rust checker independently derived each target from its seed, checked
$1\le d\le (r-1)/2$, and verified $u(dG)=u(Q)$.

```console
$ LITTLEMONTY_BITS=by5 cargo run --quiet --release --example challenge -- 10 0066
03c0
u([d]G) = u(Q)
```

</details>

[poc-gtfo]: https://gist.github.com/tarcieri/5861d8510b54b88967a97dd1f3122fe8
[selection]: #curve-selection
[curve-search]: https://www.rfc-editor.org/rfc/rfc7748.html#appendix-A.2
[curve-criteria]: https://www.rfc-editor.org/rfc/rfc7748.html#appendix-A
[base-point]: https://www.rfc-editor.org/rfc/rfc7748.html#appendix-A.3
[cm-discriminant]: https://safecurves.cr.yp.to/disc.html
[rho]: https://safecurves.cr.yp.to/rho.html
[suite-search]: curves.sage
[suite-table]: SUITE.md
[suite-tsv]: littlemonty.tsv
[suite-json]: littlemonty.json
[sea-data]: https://pari.math.u-bordeaux.fr/packages.html#seadata
[solved]: #solved-challenges
[submissions]: https://github.com/bikeshedders/littlemonty-suite/issues/1
[batches]: solutions/
[single-solve]: solutions/065.json
[batch-solve]: solutions/010-030.json
[sage-log]: https://doc.sagemath.org/html/en/reference/arithmetic_curves/sage/schemes/elliptic_curves/ell_point.html#sage.schemes.elliptic_curves.ell_point.EllipticCurvePoint_finite_field.log
[pari-dlog]: https://pari.math.u-bordeaux.fr/dochtml/html-stable/Arithmetic_functions.html#znlog
[native-rho]: https://github.com/isogeny-labs/cryptanalysis/blob/7405c357725a5262d815e3c7a8ec26035aab7ea5/src/rho.c
[metal-rho]: https://github.com/isogeny-labs/ecc-challenges/blob/d62cd62b01b4e4bb91f613cfcee6633b12e5b43d/worker/generic/engine_metal.mm

<!-- BEGIN SOLVER LINKS -->

[solver-grittygrease]: https://github.com/grittygrease
[solver-str4d]: https://github.com/str4d
[solver-tarcieri]: https://github.com/tarcieri

<!-- END SOLVER LINKS -->
