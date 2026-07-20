use clap::{Arg, Command};
use rust_battleship::BattleShip;
use rust_battleship::client::initialize_client;
use rust_battleship::server::initialize_server;

#[tokio::main]
async fn main() {
    let matches = Command::new("battleship")
        .about("Host or connect to a terminal game of battleship.")
        .subcommand_required(true)
        .subcommand(
            Command::new("host")
                .about("Host a game of battleship.")
                .arg(
                    Arg::new("port")
                        .help("The port to host the server")
                        .long("port")
                        .short('p')
                        .default_value("8080"),
                ),
        )
        .subcommand(
            Command::new("connect")
                .about("Connect to a game of battleship.")
                .arg(Arg::new("ip").help("The IP of the host.").required(true))
                .arg(
                    Arg::new("port")
                        .help("The port on which the server is being hosted")
                        .long("port")
                        .short('p')
                        .required(true),
                ),
        )
        .get_matches();

    match matches.subcommand() {
        Some(("host", sub_matches)) => {
            let port = sub_matches
                .get_one::<String>("port")
                .expect("Has default value");
            let ip = local_ip_address::local_ip().expect("Error retrieving local ip address");
            let full_ip = format!("{}:{}", ip, port);
            println!("Server successfully booted on {full_ip}");
            initialize_server(&full_ip).await;
        }
        Some(("connect", sub_matches)) => {
            let ip = sub_matches
                .get_one::<String>("ip")
                .expect("Required by clap");
            let port = sub_matches
                .get_one::<String>("port")
                .expect("Required by clap");
            let full_ip = format!("{}:{}", ip, port);
            initialize_client(&full_ip).await;
        }
        _ => unreachable!("Subcommand is required"),
    }
}
