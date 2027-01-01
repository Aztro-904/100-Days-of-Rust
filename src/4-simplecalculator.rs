use std::io::{self, Write};

fn main() -> io::Result<()> {

    print!("Enter: ");

    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let parts: Vec<&str> = input.split_whitespace().collect();

    let left: f64 = parts[0].parse().unwrap();
    let operator = parts[1];
    let right: f64 = parts[2].parse().unwrap();

    let result = match operator {
        "+" => left + right,
        "-" =>  left - right,
        "*" =>  left * right,
        "/" =>  left / right,
        _ => panic!("unsupported operator")

    };

    println!("{result}");

    Ok(())

}