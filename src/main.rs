use clap::Parser;
use rand::Rng;

#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value_t = 12)]
    length: usize,

    #[arg(short, long, default_value_t = false)]
    special: bool,
}

fn main() {
    let args = Args::parse();

    match generate_password(args.length, args.special) {
        Ok(password) => println!("Your password: {}", password),
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn generate_password(length: usize, is_special: bool) -> Result<String, &'static str> {
    if length < 4 {
        return Err("The password length must be at least 4 characters.");
    }
    if length >= 10000 {
        return Err("It is too much, bro!");
    }
    let letters: &str = "abcdefghijklmnopqrstuvwxyz";
    let uppercase: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let digits: &str = "0123456789";
    let special: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";

    let mut charset = String::from(letters);
    charset.push_str(uppercase);
    charset.push_str(digits);

    if is_special {
        charset.push_str(special);
    }

    // Convert the string to a character vector for easy access
    let charset_chars: Vec<char> = charset.chars().collect();

    // Create a random number generator
    let mut rng = rand::thread_rng();

    // Generate a password by collecting characters from the pool
    let password: String = (0..length)
        .map(|_| {
            // Select a random index in the range from 0 to the pool length
            let idx = rng.gen_range(0..charset_chars.len());
            charset_chars[idx]
        })
        .collect();

    // Recursive call if check fails
    match ensure_password_strength(&password, is_special) {
        Ok(_) => Ok(password),
        Err(_) => {
            // println!(">");
            generate_password(length, is_special)
        }
    }
}

// Checks that the password contains the required character types
fn ensure_password_strength(password: &str, is_special: bool) -> Result<(), &'static str> {
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password
        .chars()
        .any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c));

    if !has_lowercase {
        return Err("The password does not contain lowercase letters");
    }
    if !has_uppercase {
        return Err("The password does not contain capital letters");
    }
    if !has_digit {
        return Err("The password does not contain numbers");
    }
    if is_special && !has_special {
        return Err("The password does not contain special characters");
    }

    Ok(())
}
