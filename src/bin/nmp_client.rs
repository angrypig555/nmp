use std::env;
use std::fs;
use std::io::Error;
use std::io::ErrorKind::InvalidData;
use std::io::Write;
use std::path::Path;
use std::net::TcpStream;
use std::io::Read;

use nmp::GREET;
use nmp::NONCE;

use nmp::OK;
use nmp::RESPONSE;
use nmp::apikey::client_auth_hmac_sha256;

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

fn main() -> std::io::Result<()>{
    println!("nmp client");
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args.len() > 4 {
        panic!("invalid amount of arguments, see help for arguments");
    }
    let mut ip = "127.0.0.1:9451".to_string();
    if args[1] == "help" {
        println!("Network Messaging Protocol\nTool to relay MQTT messages as push notifications\nUsage: nmp_client [ARG]\nAPI key should be set as NMP_KEY environment variable\nArguments:\nhelp - displays this menu\nIP_ADDR - connect using the IP_ADDR provided\nLicensed under the MIT license");
    } else {
        ip = format!("{}:9451", &args[1]);
    }
    let api_key = load_key();
    println!("attempting to connect to nmp server at {ip}");
    let mut stream = TcpStream::connect(ip)?;
    stream.write(&[GREET])?;
    let mut buf = [0u8; 1024];
    stream.read(&mut buf)?;
    if buf[0] != NONCE {
        return Err(Error::new(InvalidData, "Nonce byte incorrect, is the server correct?"))
    }
    let nonce: [u8; 32] = buf[1..33].try_into().expect("failed to convert nonce into [u8; 32], serverside error?");
    println!("received nonce {:?}", nonce);
    println!("completing challenge...");
    let hmac_response = client_auth_hmac_sha256(nonce, api_key);
    let mut response_vec:Vec<u8> = Vec::new();
    response_vec.push(RESPONSE);
    response_vec.extend(hmac_response);
    println!("sending response");
    stream.write_all(&response_vec)?;
    stream.read(&mut buf)?;
    if buf[0] != OK {
        println!("failed challenge, invalid api key");
    } else {
        println!("authenticated succesfully");
    }
    Ok(())
}