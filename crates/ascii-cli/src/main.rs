fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = ascii_cli::dispatch(&args);
    if out.code == 2 {
        eprint!("{}", out.stdout);
    } else {
        print!("{}", out.stdout);
    }
    std::process::exit(out.code);
}
