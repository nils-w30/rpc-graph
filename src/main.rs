fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}

#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }

#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
// rev 9 (2026-12-23): simplify config (check=177ms, ref=c4ff)
