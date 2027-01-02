use std::io;
use std::io::Write;

fn main() {

    let mut temperature = String::new();

    print!("Enter a temperature: ");

    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut temperature).unwrap();

    let temperature: f64 = temperature.trim().parse().unwrap();

    print!("Convert to (C/F): ");
    io::stdout().flush().unwrap();
    
    
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();



    let converted = match choice.trim() {
    "C" => temperature * 9.0 / 5.0 + 32.0,
    "F" => (temperature - 32.0) * 5.0 / 9.0,
    _ => {
        println!("Invalid choice");
        return;
    }
};

println!("Converted temperature: {:.2}", converted);


    println!("Temperature: {}", choice);
    

}