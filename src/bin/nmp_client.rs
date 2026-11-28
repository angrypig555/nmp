use std::env;
use std::fs;
use std::io::Error;
use std::io::ErrorKind::InvalidData;
use std::io::Write;
use std::path::Path;
use std::net::TcpStream;
use std::io::Read;
use std::process::Command;

use nmp::GREET;
use nmp::HEARTBEAT;
use nmp::MESSAGE;
use nmp::NONCE;
use nmp::BYE;
use nmp::OK;
use nmp::RESPONSE;
use nmp::apikey::client_auth_hmac_sha256;

#[cfg(windows)]
compile_error!("The NMP client currently only works on linux due to notify-send");

#[cfg(target_os = "macos")]
compile_error!("The NMP client currently only works on linux due to notify-send");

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
    Command::new("notify-send").arg("NMP").arg("Connected succesfully").arg("--icon=dialog-information").status()?;
    loop {
        stream.read(&mut buf)?;
        if buf[0] == MESSAGE {
            println!("received message");
            let title_len_bytes: [u8; 4] = buf[1..5].try_into().map_err(|_| Error::new(InvalidData, "len not long enough"))?;
            let title_len = u32::from_be_bytes(title_len_bytes) as usize;
            let title = String::from_utf8_lossy(&buf[5..(title_len + 5)]).to_string();
            let message_len_bytes: [u8; 4] = buf[(title_len + 5)..(title_len + 9)].try_into().map_err(|_| Error::new(InvalidData, "len not long enough"))?;
            let message_len = u32::from_be_bytes(message_len_bytes) as usize;
            let message = String::from_utf8_lossy(&buf[(title_len + 9)..(title_len + message_len + 9)]).to_string();
            println!("MESSAGE: {}\n{}", title, message);
            Command::new("notify-send").arg(title).arg(message).arg("--icon=dialog-information").status()?;
        } else if buf[0] == HEARTBEAT {
            println!("received heartbeat");
            stream.write_all(&[OK])?;
        } else if buf[0] == BYE {
            eprintln!("remote server shut down, exiting");
            Command::new("notify-send").arg("NMP").arg("Remote server shut down, exiting").arg("--icon=application-exit-symbolic").arg("--urgency=critical").status()?;
        } else {
            return Err(Error::new(InvalidData, "Received invalid byte"))
        }
    }
    Ok(())
}