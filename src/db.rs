use rusqlite::{params, Connection, Error as SqliteError, OptionalExtension};
use std::path::Path;

pub struct StoredPassword {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub salt: Vec<u8>,
}

pub fn setup_db(path_str: &str) -> Result<Connection, SqliteError> {
    let path = Path::new(&path_str);
    let conn = Connection::open(path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS passwords (
            name TEXT PRIMARY KEY NOT NULL,
            ciphertext BLOB NOT NULL,
            nonce BLOB NOT NULL,
            salt BLOB NOT NULL
        )",
        [],
    )?;

    Ok(conn)
}

pub fn read_by_name(conn: &Connection, name: &str)-> Result<Option<StoredPassword>, SqliteError>{
    conn.query_row(
        "SELECT ciphertext, nonce, salt FROM passwords WHERE name = ?1",
        [name],
        |row| {
            Ok(StoredPassword {
                ciphertext: row.get(0)?,
                nonce: row.get(1)?,
                salt: row.get(2)?,
            })
        },
    )
        .optional()
}

pub fn insert_db(conn: &Connection,name: &str, ciphertext: &[u8], nonce: &[u8], salt: &[u8])-> Result<(), SqliteError>{
    if read_by_name(conn, name)?.is_some() {
        println!("пароль уже существует");
        return Ok(())
    }
    conn.execute("INSERT INTO passwords (name, ciphertext, nonce, salt) VALUES(?1, ?2, ?3, ?4)",
                 params![name,ciphertext,nonce,salt]
    )?;
    Ok(())
}

pub fn remove_db(conn: &Connection,name: &str) -> Result<(), SqliteError>{
    if !read_by_name(conn, name)?.is_some() {
        println!("пароль не существует");
        return Ok(())
    }
    conn.execute("DELETE FROM passwords WHERE name = ?1", params![name]);
    Ok(())
}

