use djcs_contracts::write_typescript_contracts;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let target = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("apps/desktop/src/bindings/contracts.generated.ts"));
    write_typescript_contracts(&target)?;
    println!("Generated TypeScript contracts at {}", target.display());
    Ok(())
}
