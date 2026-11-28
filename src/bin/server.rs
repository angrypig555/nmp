use std::path::Path;
use std::{f32::consts::E, fs::File};
use std::{env, fs};

use hmac::digest::Key;
use nmp::apikey::{self, generate_key};
use tokio::net::{TcpListener, TcpStream};

fn load_key() -> String{
    let env_var = "NMP_KEY";
    match env::var(env_var) {
        Ok(val) => {
            let secret_path = Path::new(&val);
            if secret_path.exists() && secret_path.is_file() {
                return fs::read_to_string(secret_path).expect("failed to read secret");
            } else {
                return val
            }
        }
        Err(e) => {
            panic!("{e}\nenvironment variable NMP_KEY not set, have you generated a key using the generate_key binary?")
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()>{
    println!("nmp server");
    let key = load_key();
    println!("loaded api key");
    let addr = "0.0.0.0:9451";
    let listener = TcpListener::bind(addr).await?;
    println!("listening on {addr}");
    loop {
        let (sock, addr) = listener.accept().await?;
        println!("new connection from {addr}");
        tokio::spawn(async move {
            if let Err(e) = handle_client(sock).await {
                eprintln!("CONNECTION ERROR: {addr}, {e}");
            }
        });
    }
    Ok(())
}

async fn handle_client(mut socket: TcpStream) -> std::io::Result<()> {
    let mut buf = [0u8; 1024];
    Ok(())
}