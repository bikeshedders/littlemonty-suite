//! Emit the selected Sage parameter records. Set `LITTLEMONTY_REGENERATE=1` to recompute them.

fn main() {
    print!(
        "{}",
        include_str!(concat!(env!("OUT_DIR"), "/littlemonty.tsv"))
    );
}
