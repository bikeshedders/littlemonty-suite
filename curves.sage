# Generate a tab-separated parameter record for each requested LittleMonty field width.
# Run `sage curves.sage by5` for the complete table or pass individual field widths.
from hashlib import sha256
import sys

HEADER = "bits p A r twist_r u v abs_D k twist_k target".split()
MAX_BITS = 220


def coefficient(p):
    # Appendix A.2: the first canonical A with both orders four times a prime.
    a = 6
    while a < p:
        e = pari.ellinit([0, a, 0, 1, 0], p)
        # For small fields the desired prime factor may itself be small.
        n = ZZ(e.ellcard() if p.nbits() <= 40 else e.ellsea(-4))
        if n:
            nt = 2*(p + 1) - n
            r, rt = n // 4, nt // 4
            if n == 4*r and nt == 4*rt and r.is_prime(proof=True) and rt.is_prime(proof=True):
                return a, r, rt
        a += 4
    return None


def base_point(E, a, r):
    F = E.base_field()
    for u in range(1, F.order()):
        x = F(u)
        rhs = x * (x*(x + a) + 1)
        if rhs.is_square():
            v = rhs.sqrt()
            G = E(x, -v if ZZ(v) % 2 else v)
            if (r*G).is_zero():
                return G
    raise ArithmeticError("no prime-order base point")


def challenge(E, a, bits):
    F = E.base_field()
    digest = sha256(f"PoC||GTFO-LittleMonty{bits}".encode("ascii")).digest()
    while True:
        u = ZZ(int.from_bytes(digest, "big")) >> (256 - bits)
        if u < F.order():
            x = F(u)
            rhs = x * (x*(x + a) + 1)
            if rhs and rhs.is_square():
                Q = 4*E(x, rhs.sqrt())
                if not Q.is_zero():
                    return Q
        digest = sha256(digest).digest()


def for_prime(bits, p):
    candidate = coefficient(p)
    if candidate is None:
        return None
    a, r, rt = candidate
    t = p + 1 - 4*r
    if t in (0, 1):
        return None
    d = abs(fundamental_discriminant(t^2 - 4*p))
    if bits > 100 and d <= 2^100:
        return None
    k = Mod(p, r).multiplicative_order()
    kt = Mod(p, rt).multiplicative_order()
    if 100*k <= r-1 or 100*kt <= rt-1:
        return None
    E = EllipticCurve(GF(p), [0, a, 0, 1, 0])
    G = base_point(E, a, r)
    Q = challenge(E, a, bits)
    # A unique multiple of r lies in the Hasse interval.
    if t^2 > 4*p or r^2 <= 16*p or not (r*Q).is_zero():
        raise ArithmeticError("inconsistent curve or challenge order")
    return [p, a, r, rt, G[0], G[1], d, k, kt, Q[0]]


def parameters(bits):
    # Appendix A takes p as input. Try the largest 3-mod-4 prime first.
    p = 2^bits - 1
    while p.nbits() == bits:
        if p.is_prime(proof=True):
            row = for_prime(bits, p)
            if row is not None:
                return row
        p -= 4
    raise ArithmeticError(f"no qualifying {bits}-bit field")


def main(args):
    if args in (["by5"], ["by10"]):
        widths = range(10, MAX_BITS + 1, int(args[0][2:]))
    else:
        widths = [ZZ(arg) for arg in args]
    if not widths or any(b < 10 or b > MAX_BITS for b in widths) or len(set(widths)) != len(widths):
        raise SystemExit(f"usage: sage curves.sage by5 | by10 | BITS... (10 through {MAX_BITS})")
    proof.all(True)
    pari.default("factor_proven", 1)
    print("\t".join(HEADER), flush=True)
    for bits in sorted(widths):
        values = parameters(bits)
        print("\t".join([str(bits)] + [ZZ(v).str(16) for v in values]), flush=True)


main(sys.argv[1:])
