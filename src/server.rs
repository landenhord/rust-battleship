use crate::{BattleShip, CoordinatePoint, CoordinateRange};
use std::str::FromStr;
use std::sync::Arc;
use tokio::io;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter};
use tokio::net::{TcpListener, TcpStream};

pub async fn initialize_server(address: &str) {
    let listener = TcpListener::bind(address).await.expect("Failed to bind");

    match listener.accept().await {
        Ok((stream, _)) => {
            println!("Game initiated");
            handle_server(stream).await;
        }
        Err(_) => panic!(),
    }
}

async fn handle_server(stream: TcpStream) {
    let (mut reader, mut writer) = stream.into_split();

    let player1 = tokio::spawn(async move {
        let mut player = BattleShip::new();
        let stdin = io::stdin();
        let mut reader = BufReader::new(stdin);
        let mut writer = io::stdout();

        while player.get_ships_left() > 0 {
            writer
                .write_all(format!("{}", player.print_ship_board()).as_bytes())
                .await
                .unwrap();
            writer
                .write_all(
                    "Enter the row-column coordinate pair of where to place the ship (start - end)"
                        .as_bytes(),
                )
                .await
                .unwrap();

            let mut coordinates = String::new();
            reader
                .read_line(&mut coordinates)
                .await
                .expect("Failed to read line");
            let coordinates = match CoordinateRange::from_str(&coordinates) {
                Ok(range) => range,
                Err(e) => {
                    writer.write_all(format!("{e}\n").as_bytes()).await.unwrap();
                    continue;
                }
            };

            if let Err(e) = player.place_ship(&coordinates) {
                writer
                    .write_all(format!("{e}\n\n").as_bytes())
                    .await
                    .unwrap();
            }
        }
        println!("You've placed all of your ships!");
        println!();
        print!("{}", player.print_ship_board());

        (player, reader, writer)
    });

    let player2 = tokio::spawn(async move {
        let mut player = BattleShip::new();
        let mut reader = BufReader::new(reader);

        writer
            .write_all(format!("{}", player.get_ships_left()).as_bytes())
            .await
            .unwrap();
        while player.get_ships_left() > 0 {
            writer
                .write_all(format!("{}", player.print_ship_board()).as_bytes())
                .await
                .unwrap();

            writer
                .write_all(
                    "Enter the row-column coordinate pair of where to place the ship (start - end)"
                        .as_bytes(),
                )
                .await
                .unwrap();

            let mut coordinates = String::new();
            reader
                .read_line(&mut coordinates)
                .await
                .expect("Failed to read line");
            let coordinates = match CoordinateRange::from_str(&coordinates) {
                Ok(range) => range,
                Err(e) => {
                    println!("{e}");
                    continue;
                }
            };

            if let Err(e) = player.place_ship(&coordinates) {
                writer.write_all(format!("{e}").as_bytes()).await.unwrap();
            }
            writer
                .write_all(format!("{}", player.get_ships_left()).as_bytes())
                .await
                .unwrap();
        }

        writer
            .write_all("You've placed all of your ships\n\n".as_bytes())
            .await
            .unwrap();
        writer
            .write_all(format!("{}", player.print_ship_board()).as_bytes())
            .await
            .unwrap();

        (player, reader, writer)
    });

    let (
        (mut player1, mut in_reader, mut in_writer),
        (mut player2, mut out_reader, mut out_writer),
    ) = tokio::try_join!(player1, player2).expect("Error combining information between streams");

    in_writer.write_all("\n".as_bytes()).await.unwrap();
    out_writer.write_all("\n".as_bytes()).await.unwrap();

    let mut is_not_winner = !player1.check_if_winner() || !player2.check_if_winner();
    out_writer
        .write_all(format!("{}", is_not_winner).as_bytes())
        .await
        .unwrap();
    while is_not_winner {
        in_writer
            .write_all(format!("{}", player1.print_boards()).as_bytes())
            .await
            .unwrap();
        in_writer
            .write_all(
                "Enter the row-column coordinate pair of where to place the ship (start - end)\n"
                    .as_bytes(),
            )
            .await
            .unwrap();
        let coordinate = loop {
            let mut input = String::new();
            in_reader.read_line(&mut input).await.expect("Bad input");

            match CoordinatePoint::from_str(&input) {
                Ok(coord) => break coord,
                Err(e) => println!("{e}\n"),
            }
        };
        player1.guess(&mut player2, &coordinate);
        in_writer
            .write_all(format!("{}\n", player1.print_boards()).as_bytes())
            .await
            .unwrap();

        out_writer
            .write_all(format!("{}", player2.print_boards()).as_bytes())
            .await
            .unwrap();
        out_writer
            .write_all("Enter the row-column coordinate of where you want to guess".as_bytes())
            .await
            .unwrap();
        let coordinate = loop {
            let mut input = String::new();
            out_reader.read_line(&mut input).await.expect("Bad input");

            match CoordinatePoint::from_str(&input) {
                Ok(coord) => break coord,
                Err(e) => println!("{e}\n"),
            }
        };
        player2.guess(&mut player1, &coordinate);
        out_writer
            .write_all(format!("{}\n", player2.print_boards()).as_bytes())
            .await
            .unwrap();

        is_not_winner = !player1.check_if_winner() || !player2.check_if_winner();
        out_writer
            .write_all(format!("{is_not_winner}\n").as_bytes())
            .await
            .unwrap();
    }

    if player1.check_if_winner() {
        in_writer
            .write_all("You have won!\n".as_bytes())
            .await
            .unwrap();
        out_writer
            .write_all("The other player has won... better luck next time!\n".as_bytes())
            .await
            .unwrap();
    } else {
        in_writer
            .write_all("The other player has won... better luck next time!\n".as_bytes())
            .await
            .unwrap();
        out_writer
            .write_all("You have won!\n".as_bytes())
            .await
            .unwrap();
    }
    in_writer
        .write_all("Good game!\n".as_bytes())
        .await
        .unwrap();
    out_writer
        .write_all("Good game!\n".as_bytes())
        .await
        .unwrap();
}
