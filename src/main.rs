use std::env;

fn main() {
    println!("CLI Tool");
    let argv: Vec<String> = env::args().collect();
    println!("{argv:?}");

    let path: Vec<&str> = argv[1..]
        .iter()
        .map(|s| s.as_ref())
        .collect();
    let path = path.as_slice();
    println!("{path:?}");
}
