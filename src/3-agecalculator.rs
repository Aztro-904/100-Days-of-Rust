use std::io;
use std::io::Write;

fn main() -> io::Result<()> {
    let mut birth_year = String::new();

    print!("What year were you born? ");

    io::stdout().flush()?;
    io::stdin().read_line(&mut birth_year)?;

    let birth_year = birth_year.trim();
    let birth_year: i32 = birth_year
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "please enter a valid year"))?;
    let current_year: i32 = chrono::Local::now()
        .format("%Y")
        .to_string()
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "could not get current year"))?;

    if birth_year > current_year {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "birth year cannot be in the future",
        ));
    }

    println!("You are {} years old.", current_year - birth_year);
    Ok(())
}
