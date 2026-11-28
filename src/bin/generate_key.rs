use nmp::apikey::generate_key;

fn main() {
    println!("nmp key generator");
    println!("generating key...");
    let key = generate_key();
    println!("KEY: {key}");
    println!("DO NOT SHARE THIS KEY WITH ANYONE, THIS IS A PASSWORD");
    println!("Set the NMP_KEY environment variable to this key e.g NMP_KEY=NMP_KEY:1234567...\nOR\nset the NMP_KEY environment variable to the path of a file containing this key e.g NMP_KEY=/run/secrets/my_nmp_key_secret (only on server)\non both the server and the client to be able to login");
}
