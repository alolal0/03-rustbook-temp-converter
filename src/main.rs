use std::io;

fn main() {
    println!("Temperature converter tool");
    loop {
        println!(
            "If you want to convert °F to °C type 'f' (lowercase), if you want to convert °C to °F type 'c' (lowercase)"
        );
        let mut x = String::new();
        io::stdin()
            .read_line(&mut x)
            .expect("Failed to read the line");
        match x.trim() {
            "f" | "c" => {}
            _ => {
                println!("Invalid input");
                continue;
            }
        }
        println!(
            "Please write the temperature (degrees) you want to convert. You can use decimal numbers; however the result prints only one decimal"
        );
        let mut y = String::new();
        io::stdin()
            .read_line(&mut y)
            .expect("Failed to read the line");

        let y = match y.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match x.trim() {
            "f" => f_to_c(y),
            "c" => c_to_f(y),
            _ => println!("Invalid input"),
        }
    }
}

fn f_to_c(y: f64) {
    println!("We are converting {y}°F into °C");
    let c = (y - 32.0) * (5.0 / 9.0);
    println!("{y:.1}°F equals {c:.1}°C");
}

fn c_to_f(y: f64) {
    println!("We are converting {y}°C into °F");
    let f = ((9.0 / 5.0) * y) + 32.0;

    println!("{y:.1}°C equals {f:.1}°F");
}
