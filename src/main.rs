use pass_vault::argon_key;
use pass_vault::vault::Vault;
use std::fs;
use std::io::{stdin,  Error,Write};
fn main() -> Result<(), Error> {

  let path = String::from("misc_data/output.txt");
  let mut key = String::new();
  stdin().read_line(&mut key);
  let mut vault = Vault::new(key.as_str());

  loop{
    let mut input = String::new();
    stdin().read_line(&mut input);
    input = input.trim().to_string();
    if input.eq("exit") {
      break;
    }
    let mut splits = input.split_whitespace(); // возвращет только не нулевую длину - доп проверок не надо
    let Some(name) = splits.next() else {
      println!("Missing name");
      continue;
    };
    let Some(password) = splits.next() else {
      println!("Missing password");
      continue;
    };

    vault.add_password(name, password)
    }

  let mut file = fs::File::create(&path)?; // создает или перезаписывает файл
  for password in vault.get_passwords(){
    // write_all гарантиурет что все байты буудт записаны

    file.write_all(format!("{} : {}\n", password.get_name(), password.get_password()).as_bytes());
  }

  Ok(())
}
