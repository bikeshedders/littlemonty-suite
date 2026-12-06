//! Reproduce LittleMonty160, using PARI/GP with the seadata package for point counting.
//! The Rust loops implement the selection rules. The calculator handles exact arithmetic.
use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

struct Pari {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Pari {
    fn start() -> io::Result<Self> {
        let mut child = Command::new("gp")
            .args(["-fq", "-s", "128M"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Ok(Self {
            child,
            input,
            output,
        })
    }

    fn request(&mut self, expression: &str) -> io::Result<String> {
        writeln!(self.input, "iferr({expression},ex,print(\"ERROR: \",ex))")?;
        self.input.flush()?;
        let mut reply = String::new();
        if self.output.read_line(&mut reply)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "PARI/GP exited",
            ));
        }
        if reply.starts_with("ERROR: ") {
            return Err(io::Error::other(reply));
        }
        Ok(reply.trim_end().to_owned())
    }

    fn set(&mut self, assignments: &str) -> io::Result<()> {
        let reply = self.request(&format!("{assignments};print(\"OK\")"))?;
        assert_eq!(reply, "OK");
        Ok(())
    }

    fn value(&mut self, expression: &str) -> io::Result<String> {
        self.request(&format!("print({expression})"))
    }

    fn holds(&mut self, expression: &str) -> io::Result<bool> {
        match self.value(expression)?.as_str() {
            "0" => Ok(false),
            "1" => Ok(true),
            other => Err(io::Error::other(format!("expected a boolean, got {other}"))),
        }
    }
}

impl Drop for Pari {
    fn drop(&mut self) {
        let _ = writeln!(self.input, "quit");
        let _ = self.input.flush();
        let _ = self.child.wait();
    }
}

fn main() -> io::Result<()> {
    let mut gp = Pari::start()?;
    // Use proven prime factors for the embedding degrees and fundamental CM discriminant.
    gp.set("default(factor_proven,1)")?;

    // Project-specific field choice; Appendix A takes this prime as an input.
    for c in (1u64..).step_by(4) {
        gp.set(&format!("p = 2^160 - {c}"))?;
        if gp.holds("isprime(p)")? {
            println!("c = {c}");
            break;
        }
    }

    // RFC 7748, Appendix A.2: exact cofactors (4, 4), smallest positive A > 2.
    for i in 1u64.. {
        let a = 4 * i + 2;
        gp.set(&format!(
            "A = {a}; E = ellinit([0,A,0,1,0],p); n = ellsea(E,-4)"
        ))?;
        // ellsea with negative torsion returns 0 early if an odd small factor is detected
        // on either side; a nonzero result is the exact curve order.
        if !gp.holds("n != 0")? {
            continue;
        }
        gp.set("nt = 2*(p+1)-n")?;
        if !gp.holds("n%4 == 0 && nt%4 == 0")? {
            continue;
        }
        gp.set("l = n/4; lt = nt/4")?;
        if !gp.holds("isprime(l) && isprime(lt)")? {
            continue;
        }

        // Check the appendix's additional requirements on its first cofactor match.
        gp.set("t=p+1-n; D=coredisc(t^2-4*p); k=znorder(Mod(p,l)); kt=znorder(Mod(p,lt))")?;
        assert!(gp.holds("t != 0 && t != 1 && 100*k > l-1 && abs(D) > 2^100")?);
        assert!(gp.holds("100*kt > lt-1")?); // additionally check the twist embedding degree
        assert!(gp.holds("ellcard(E)==n && ellcard(elltwist(E))==nt")?);
        println!("a24 = {i}");
        break;
    }

    // Appendix A.3 first prime-order u. Fix the sign by choosing the even lift.
    for u in 1u64.. {
        gp.set(&format!("u={u}; rhs=Mod(u^3+A*u^2+u,p)"))?;
        if !gp.holds("issquare(rhs)")? {
            continue;
        }
        gp.set("v=lift(sqrt(rhs)); v=if(v%2,p-v,v); G=[Mod(u,p),Mod(v,p)]")?;
        if gp.holds("ellmul(E,G,l)==[0]")? {
            break;
        }
    }

    // A finite point of order l proves l divides #E. Only one multiple of l
    // lies in Hasse's interval because l > 4*sqrt(p).
    assert!(gp.holds("t^2<=4*p && l^2>16*p && n==4*l")?);
    for name in [
        "p", "A", "n", "l", "nt", "lt", "t", "D", "k", "kt", "u", "v",
    ] {
        println!("{name} = {}", gp.value(name)?);
    }
    for d in [2, 3, 7, 17] {
        println!("[{d}]G = {}", gp.value(&format!("lift(ellmul(E,G,{d}))"))?);
    }
    Ok(())
}
