use std::{env, fs};
fn main() {
    let cfg = fs::read_to_string(env::args().nth(1).unwrap_or("certs.toml".into())).unwrap();
    for line in cfg.lines().filter(|l| l.starts_with("path = ")) {
        let p = line.trim_start_matches("path = ").trim_matches('"');
        let text = fs::read_to_string(p).unwrap_or_default();
        let fm = text.split("---").nth(1).unwrap_or("").trim().replace('\n', "; ");
        println!("{{\"file\":\"{}\",\"frontmatter\":\"{}\"}}", p, fm);
    }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
