use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

use crate::{BattleShip, CoordinatePoint, CoordinateRange};

pub fn initialize_server(address: &str, player1: &mut BattleShip, player2: &mut BattleShip) {
    let listener = TcpListener::bind(address).expect("Failed to bind");

    match listener.accept() {
        Ok((stream, _)) => {
            println!("Game initiated");
            handle_server(stream, player1, player2);
        }
        Err(_) => panic!(),
    }
}

fn handle_server(stream: TcpStream, player1: &mut BattleShip, player2: &mut BattleShip) {
    let mut reader = BufReader::new(stream.try_clone().expect("Failed to clone stream"));
    let mut writer = stream.try_clone().expect("Failed to clone stream");

    while player1.get_ships_left() > 0 {
        print!("{}", player1.print_ship_board());
        println!("Enter the row-column coordinate pair of where to place the ship (start - end)");

        let mut coordinates = String::new();
        io::stdin()
            .read_line(&mut coordinates)
            .expect("Failed to read line");
        let ascii_uppercase = coordinates.to_ascii_uppercase();
        let coordinates: Vec<&str> = ascii_uppercase
            .trim()
            .split(&['-', ',', ':'][..])
            .map(|coord| coord.trim())
            .collect();
        if coordinates.len() != 2 {
            println!("Two coordinates need to be provided\n");
            continue;
        } else if coordinates[0].len() != 2 || coordinates[1].len() != 2 {
            println!("Coordinates are of incorrect length\n");
            continue;
        }

        let coordinates = match CoordinateRange::new(coordinates[0], coordinates[1]) {
            Ok(coordinates) => coordinates,
            Err(e) => {
                println!("{e}\n");
                continue;
            }
        };

        match player1.can_place_ship(&coordinates) {
            Ok(_) => player1.place_ship(&coordinates),
            Err(e) => println!("{e}\n"),
        }
    }
    println!("You've placed all of your ships!");
    println!();
    print!("{}", player1.print_ship_board());

    println!("The other player is placing their ships...");

    writeln!(writer, "{}", player2.get_ships_left()).unwrap();
    while player2.get_ships_left() > 0 {
        write!(writer, "{}", player2.print_ship_board()).unwrap();
        writeln!(
            writer,
            "Enter the row-column coordinate pair of where to place the ship (start - end)"
        )
        .unwrap();

        let mut coordinates = String::new();
        reader
            .read_line(&mut coordinates)
            .expect("Failed to read line");
        let ascii_uppercase = coordinates.to_ascii_uppercase();
        let coordinates: Vec<&str> = ascii_uppercase
            .trim()
            .split(&['-', ',', ':'][..])
            .map(|coord| coord.trim())
            .collect();
        if coordinates.len() != 2 {
            writeln!(writer, "Two coordinates need to be provided\n").unwrap();
            continue;
        } else if coordinates[0].len() != 2 || coordinates[1].len() != 2 {
            writeln!(writer, "Coordinates are of incorrect length\n").unwrap();
            continue;
        }

        let coordinates = match CoordinateRange::new(coordinates[0], coordinates[1]) {
            Ok(coordinates) => coordinates,
            Err(e) => {
                println!("{e}\n");
                continue;
            }
        };

        match player2.can_place_ship(&coordinates) {
            Ok(_) => player2.place_ship(&coordinates),
            Err(e) => writeln!(writer, "{e}").unwrap(),
        }
        writeln!(writer, "{}", player2.get_ships_left()).unwrap();
    }
    writeln!(writer, "You've placed all of your ships").unwrap();
    writeln!(writer).unwrap();
    write!(writer, "{}", player2.print_ship_board()).unwrap();

    println!();
    writeln!(writer).unwrap();

    let mut is_not_winner = !player1.check_if_winner() || !player2.check_if_winner();
    writeln!(writer, "{is_not_winner}").unwrap();
    while is_not_winner {
        print!("{}", player1.print_boards());
        println!("Enter the row-column coordinate of where you want to guess");
        let coordinate = loop {
            let mut input = String::new();
            io::stdin().read_line(&mut input).expect("Bad input");
            let input = input.to_ascii_uppercase();
            let input = input.trim();

            match CoordinatePoint::new(input) {
                Ok(coord) => break coord,
                Err(e) => println!("{e}\n"),
            }
        };
        player1.guess(player2, &coordinate);
        print!("{}", player1.print_boards());
        println!();

        write!(writer, "{}", player2.print_boards()).unwrap();
        writeln!(
            writer,
            "Enter the row-column coordinate of where you want to guess"
        )
        .unwrap();
        let coordinate = loop {
            let mut input = String::new();
            reader.read_line(&mut input).expect("Bad input");
            let input = input.to_ascii_uppercase();
            let input = input.trim();
            
            match CoordinatePoint::new(input) {
                Ok(coord) => break coord,
                Err(e) => println!("{e}\n"),
            }
        };
        player2.guess(player1, &coordinate);
        write!(writer, "{}", player2.print_boards()).unwrap();
        writeln!(writer).unwrap();

        is_not_winner = !player1.check_if_winner() || !player2.check_if_winner();
        writeln!(writer, "{is_not_winner}").unwrap();
    }

    if player1.check_if_winner() {
        println!("You have won!");
        writeln!(writer, "The other player has won... better luck next time!").unwrap();
    } else {
        println!("The other player has won... better luck next time!");
        writeln!(writer, "You have won!").unwrap();
    }
    println!("Good game!");
    writeln!(writer, "Good game!").unwrap();
}
