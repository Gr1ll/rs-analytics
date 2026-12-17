use argon2::Argon2;
use argon2::password_hash::PasswordHasher;

fn main() {
    let password = std::env::args()
        .nth(1)
        .expect("usage: hash_password <password>");
    // A random salt is generated internally from the OS RNG.
    let hash = Argon2::default()
        .hash_password(password.as_bytes())
        .expect("hashing failed")
        .to_string();
    println!("{hash}");
}
