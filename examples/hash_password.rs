use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, SaltString};

fn main() {
    let password = std::env::args()
        .nth(1)
        .expect("usage: hash_password <password>");
    let salt = SaltString::generate(&mut rand_core::OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("hashing failed")
        .to_string();
    println!("{hash}");
}
