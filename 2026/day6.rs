use ::std::fs;

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let _input: Vec<u8> = fs::read("./day6.txt")?;
    // TODO: implementation
    Ok(())
}
