use std::fs::read;
/// # env variables required to be set:
/// - NMP_KEY
/// - NMP_MSG_TITLE
/// - NMP_MSG
/// - NMP_MQTT_BROKER_IP
/// - NMP_MQTT_BROKER_USER
/// - NMP_MQTT_BROKER_PASSWORD
/// - NMP_MQTT_EVENT
/// 

use std::io::Error;
use std::io::ErrorKind::InvalidData;
use std::path::Path;
use std::{f32::consts::E, fs::File};
use std::{env, fs};
use std::sync::Arc;
use hmac::digest::Key;
use nmp::{BYE, FAIL, GREET, HEARTBEAT, MESSAGE, NONCE, OK, RESPONSE};
use nmp::apikey::{self, generate_key, generate_nonce, server_verify_auth_hmac_sha256};
use tokio::net::tcp::OwnedReadHalf;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use tokio::time::{self, Duration};
use tokio::sync::Mutex;
use tokio::signal::unix::{signal, SignalKind};

struct Message {
    title: String,
    title_len: u32,
    message: String,
    message_len: u32,
}

struct MqttCredentials {
    broker: String,
    user: String,
    password: String,
    event: String,
}

fn load_key() -> String{
    let env_var = "NMP_KEY";
    match env::var(env_var) {
        Ok(val) => {
            let secret_path = Path::new(&val);
            if secret_path.exists() && secret_path.is_file() {
                return fs::read_to_string(secret_path).expect("failed to read secret").trim_end_matches(['\r', '\n']).to_string();
            } else {
                return val
            }
        }
        Err(e) => {
            panic!("{e}\nenvironment variable NMP_KEY not set, have you generated a key using the nmp_generate_key binary?")
        }
    }
}

fn load_message() -> Message {
    let title = "NMP_MSG_TITLE";
    match env::var(title) {
        Ok(val) => {
            let msg = "NMP_MSG";
            match env::var(msg) {
                Ok(msgval) => {
                    let title_len: u32 = val.len().try_into().expect("message too large for len to fit into u32");
                    let msg_len: u32 = msgval.len().try_into().expect("message too large for len to fit into u32");
                    return Message { 
                        title: val.to_string(),
                        title_len: title_len,
                        message: msgval.to_string(),
                        message_len: msg_len,
                    }
                }
                Err(e) => {
                    panic!("{e}\nenvironment variable NMP_MSG not set")
                }
            }
        }
        Err(e) => {
            panic!("{e}\nenvironment variable NMP_MSG_TITLE not set")
        }
    }
}

fn load_mqtt_credentials() -> MqttCredentials {
    let broker_env = "NMP_MQTT_BROKER_IP";
    let user_env = "NMP_MQTT_BROKER_USER";
    let pass_env = "NMP_MQTT_BROKER_PASSWORD";
    let event_env = "NMP_MQTT_EVENT";
    let broker_ip;
    let broker_user;
    let broker_pass;
    let broker_event;
    match env::var(broker_env) {
        Ok(val) => {
            let secret_path = Path::new(&val);
            if secret_path.exists() && secret_path.is_file() {
                broker_ip = fs::read_to_string(secret_path).expect("failed to read secret").trim_end_matches(['\r', '\n']).to_string();
            } else {
                broker_ip = val;
            }
        }
        Err(e) => {
            panic!("{e}\nenvironment variable NMP_MQTT_BROKER_IP not set")
        }
    }
    match env::var(user_env) {
        Ok(val) => {
            let secret_path = Path::new(&val);
            if secret_path.exists() && secret_path.is_file() {
                broker_user = fs::read_to_string(secret_path).expect("failed to read secret").trim_end_matches(['\r', '\n']).to_string();
            } else {
                broker_user = val;
            }
        }
        Err(e) => {
            panic!("{e}\nenvironment variable NMP_MQTT_BROKER_USER not set")
        }
    }
    match env::var(pass_env) {
        Ok(val) => {
            let secret_path = Path::new(&val);
            if secret_path.exists() && secret_path.is_file() {
                broker_pass = fs::read_to_string(secret_path).expect("failed to read secret").trim_end_matches(['\r', '\n']).to_string();
            } else {
                broker_pass = val;
            }
        }
        Err(e) => {
            panic!("{e}\nenvironment variable NMP_MQTT_BROKER_PASSWORD not set")
        }
    }
    match env::var(event_env) {
        Ok(val) => {
            let secret_path = Path::new(&val);
            if secret_path.exists() && secret_path.is_file() {
                broker_event = fs::read_to_string(secret_path).expect("failed to read secret").trim_end_matches(['\r', '\n']).to_string();
            } else {
                broker_event = val;
            }
        }
        Err(e) => {
            panic!("{e}\nenvironment variable NMP_MQTT_EVENT not set")
        }
    }
    MqttCredentials { broker: broker_ip, user: broker_user, password: broker_pass, event: broker_event }
}

#[tokio::main]
async fn main() -> std::io::Result<()>{
    println!("nmp server");
    let key = Arc::new(load_key());
    let message = Arc::new(load_message());
    let mqtt_creds = Arc::new(load_mqtt_credentials());
    println!("loaded api key");
    let addr = "0.0.0.0:9451";
    let listener = TcpListener::bind(addr).await?;
    println!("listening on {addr}");
    let mut sigterm = signal(SignalKind::terminate())?;
    let mut sigint = signal(SignalKind::interrupt())?;
    loop {
        tokio::select! {
            res = listener.accept() => {
                let (sock, addr) = res?;
                println!("new connection from {addr}");
                let key_clone = key.clone();
                let message_clone = message.clone();
                let mqtt_creds_clone = mqtt_creds.clone();
                tokio::spawn(async move {
                    if let Err(e) = handle_client(sock, key_clone, message_clone, mqtt_creds_clone).await {
                        eprintln!("CONNECTION ERROR: {addr}, {e}");
                    }
                });
            }
            _ = sigterm.recv() => {
                println!("received SIGTERM, shutting down");
                break;
            }
            _ = sigint.recv() => {
                println!("received SIGINT, shutting down");
                break;
            }
        }
    }
    Ok(())
}

async fn handle_client(mut socket: TcpStream, key: Arc<String>, message: Arc<Message>, mqtt_creds: Arc<MqttCredentials>) -> std::io::Result<()> {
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
    let (reader, writer) = socket.into_split();
    let writer: Arc<Mutex<OwnedWriteHalf>> = Arc::new(Mutex::new(writer));
    let reader: Arc<Mutex<OwnedReadHalf>> = Arc::new(Mutex::new(reader));

    let heartbeat_writer = Arc::clone(&writer);
    let heartbeat_reader = Arc::clone(&reader);
    let heartbeat_task = tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_secs(30));
        interval.set_missed_tick_behavior(time::MissedTickBehavior::Delay);
        let max_fail = 5;
        let mut failed = 0;
        loop {
            interval.tick().await;
            let mut guard = heartbeat_writer.lock().await;
            if let Err(err) = guard.write_all(&[HEARTBEAT]).await {
                eprintln!("heartbeat failed {err}");
                break;
            }
            drop(guard);
            let mut buf2 = [0u8; 2];
            let mut readguard = heartbeat_reader.lock().await;
            match time::timeout(Duration::from_secs(5), readguard.read_exact(&mut buf2)).await {
                Ok(Ok(_)) if buf2[0] == OK => {
                    println!("heartbeat succseful!");
                    if failed > 0 {
                        println!("resetting fail counter to 0");
                        failed = 0;
                    }
                }
                Ok(Ok(_)) => {
                    eprintln!("heartbeat failed, invalid byte");
                    break;
                }
                Ok(Err(e)) => {
                    eprintln!("failed to read socket (heartbeat) {e}");
                }
                Err(_) => {
                    failed += 1;
                    eprintln!("heartbeat failed, timed out {failed}/{max_fail}");
                    if failed == max_fail {
                        eprintln!("max fails reached, exiting");
                    }
                }
            }/* 
            if let Err(e) = readguard.read(&mut buf2).await {
                eprintln!("faield to read socket {e}");
                break;
            }
            if buf2[0] != OK {
                eprintln!("heartbeat failed (no response timeout)");
                break;
            } else if buf2[0] == OK {
                println!("heartbeat succesful!");
            }
            */
        }
    });

    println!("connecting to mqtt broker");
    let mut message_packet:Vec<u8> = Vec::new();
    message_packet.push(MESSAGE);
    message_packet.extend(&message.title_len.to_be_bytes());
    message_packet.extend(message.title.as_bytes());
    message_packet.extend(&message.message_len.to_be_bytes());
    message_packet.extend(message.message.as_bytes());
    let mut mqttoptions = MqttOptions::new("nmp_server", mqtt_creds.broker.to_string(), 1883);
    mqttoptions.set_keep_alive(Duration::from_secs(5));
    mqttoptions.set_credentials(mqtt_creds.user.to_string(), mqtt_creds.password.to_string());
    let (mut client, mut eventloop) = AsyncClient::new(mqttoptions, 10);
    client.subscribe(mqtt_creds.event.to_string(), QoS::AtMostOnce).await.unwrap();
    while let Ok(notification) = eventloop.poll().await {
        if let Event::Incoming(Packet::Publish(msg)) = notification {
            if msg.topic == mqtt_creds.event.to_string() {
                println!("received event, notifying client");
                let mut guard = writer.lock().await;
                guard.write_all(&message_packet).await?;
            }
        }
    }
    let mut guard = writer.lock().await;
    guard.write_all(&[BYE]).await?;
    drop(guard);
    heartbeat_task.abort();
    let _ = heartbeat_task.await;
    drop(client);
    drop(eventloop);
    drop(reader);
    drop(writer);
    println!("client handler exiting...");
    Ok(())
}