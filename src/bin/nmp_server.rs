use std::io::Error;
use std::io::ErrorKind::InvalidData;
use std::path::Path;
use std::{f32::consts::E, fs::File};
use std::{env, fs};
use std::sync::Arc;
use hmac::digest::Key;
use nmp::{FAIL, GREET, NONCE, RESPONSE, OK};
use nmp::apikey::{self, generate_key, generate_nonce, server_verify_auth_hmac_sha256};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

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
            panic!("{e}\nenvironment variable NMP_KEY not set, have you generated a key using the nmp_generate_key binary?")
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()>{
    println!("nmp server");
    let key = Arc::new(load_key());
    println!("loaded api key");
    let addr = "0.0.0.0:9451";
    let listener = TcpListener::bind(addr).await?;
    println!("listening on {addr}");
    loop {
        let (sock, addr) = listener.accept().await?;
        println!("new connection from {addr}");
        let key_clone = key.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_client(sock, key_clone).await {
                eprintln!("CONNECTION ERROR: {addr}, {e}");
            }
        });
    }
    Ok(())
}

async fn handle_client(mut socket: TcpStream, key: Arc<String>) -> std::io::Result<()> {
    let mut buf = [0u8; 1024];
    socket.read(&mut buf).await?;
    if buf[0] != GREET {
        return Err(Error::new(InvalidData, "Greet byte incorrect"))
    }
    let mut nonce_packet: Vec<u8> = Vec::new();
    let nonce = generate_nonce();
    nonce_packet.push(NONCE);
    nonce_packet.extend(nonce);
    socket.write_all(&nonce_packet).await?;
    let response_len = socket.read(&mut buf).await?;
    if buf[0] != RESPONSE {
        return Err(Error::new(InvalidData, "Client returned invalid response byte"))
    }
    let response: [u8; 32] = buf[1..33].try_into().expect("Failed to convert response into [u8; 32]");
    if !server_verify_auth_hmac_sha256(nonce, key.to_string(), &response) {
        socket.write_all(&[FAIL]).await?;
        return Err(Error::new(InvalidData, "Provided API key was invalid"))
    } else {
        println!("client succesfully authenticated!");
        socket.write_all(&[OK]).await?;
    }
    Ok(())
}