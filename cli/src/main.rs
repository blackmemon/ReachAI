#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = std::io::stdout();
    if let Err(e) = reachai_cli::run(args, &mut out).await {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
