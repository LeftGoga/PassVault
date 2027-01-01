
use pass_vault::db::{setup_db, insert_db, read_by_name};
fn main() -> Result<(), rusqlite::Error> {
    let conn = setup_db("db.sqlite")?;

    let ciphertext = [0x01, 0x02, 0xff];
    let nonce = [7u8; 24];
    let salt = [9u8; 16];

    insert_db(&conn, "github", &ciphertext, &nonce, &salt)?;

    for name in ["github", "missing"] {
        match read_by_name(&conn, name)? {
            Some(entry) => {
                println!("{name}: запись найдена");
                println!("  ciphertext = {:?}", entry.ciphertext);
                println!("  nonce совпадает: {}", entry.nonce.as_slice() == &nonce[..]);
                println!("  salt совпадает: {}", entry.salt.as_slice() == &salt[..]);
            }
            None => println!("{name}: записи нет"),
        }
    }

    Ok(())
}
