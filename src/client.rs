use tokio::io;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Stdout};
use tokio::net::tcp::ReadHalf;
use tokio::net::TcpStream;

pub async fn initialize_client(address: &str) {
    let stream = TcpStream::connect(address).await;

    match stream {
        Ok(stream) => {
            println!("Game initiated");
            handle_client(stream).await;
        }
        Err(_) => panic!("Failed to connect"),
    }
}

async fn handle_client(mut stream: TcpStream) {
    let (out_reader, mut out_writer) = stream.split();
    let mut out_reader = BufReader::new(out_reader);
    let mut in_reader = BufReader::new(io::stdin());
    let mut in_writer = io::stdout();

    let mut ships_left = String::new();
    out_reader.read_line(&mut ships_left).await.unwrap();
    let ships_left = ships_left.trim();
    let mut ships_left = ships_left.parse().unwrap();
    while ships_left > 0 {
        accept_boards(&mut out_reader, &mut in_writer).await;
        let mut line = String::new();
        out_reader.read_line(&mut line).await.unwrap();
        in_writer.write_all(line.as_bytes()).await.unwrap();

        loop {
            line.clear();
            in_reader.read_line(&mut line).await.unwrap();
            line = line.trim().to_string();
            if !line.is_empty() {
                break;
            }
        }
        out_writer.write_all(format!("{}\n", line).as_bytes()).await.unwrap();

        line.clear();
        out_reader.read_line(&mut line).await.unwrap();
        line = line.trim().to_string();
        match line.parse::<i32>() {
            Ok(num) => ships_left = num,
            // in the case that the next line is actually the error message
            Err(_) => {
                in_writer.write_all(format!("{}\n", line).as_bytes()).await.unwrap();
                line.clear();
                out_reader.read_line(&mut line).await.unwrap();
                line = line.trim().to_string();
                ships_left = line.parse().unwrap();
            }
        }
    }

    let mut line = String::new();
    out_reader.read_line(&mut line).await.unwrap();
    in_writer.write_all(format!("{}\n", line).as_bytes()).await.unwrap();
    line.clear();
    out_reader.read_line(&mut line).await.unwrap();
    in_writer.write_all(format!("{}\n", line).as_bytes()).await.unwrap();
    accept_boards(&mut out_reader, &mut in_writer).await;

    line.clear();
    out_reader.read_line(&mut line).await.unwrap();
    in_writer.write_all(format!("{}\n", line).as_bytes()).await.unwrap();

    // reading in if there is a winner
    // in java this was a static variable on the class but that is
    // not available here
    line.clear();
    out_reader.read_line(&mut line).await.unwrap();
    line = line.trim().to_string();
    let mut is_not_winner = line.parse::<bool>().unwrap();
    while is_not_winner {
        accept_boards(&mut out_reader, &mut in_writer).await;
        line.clear();
        out_reader.read_line(&mut line).await.unwrap();
        in_writer.write_all(format!("{}\n", line).as_bytes()).await.unwrap();

        let mut input = String::new();
        loop {
            input.clear();
            in_reader.read_line(&mut input).await.unwrap();
            input = input.trim().to_string();
            if !input.is_empty() {
                break;
            }
        }
        out_writer.write_all(format!("{}\n", input).as_bytes()).await.unwrap();

        accept_boards(&mut out_reader, &mut in_writer).await;
        line.clear();
        out_reader.read_line(&mut line).await.unwrap();
        println!("{line}");

        line.clear();
        out_reader.read_line(&mut line).await.unwrap();
        line = line.trim().to_string();
        is_not_winner = line.parse().unwrap();
    }

    line.clear();
    out_reader.read_line(&mut line).await.unwrap();
    println!("{line}");
    line.clear();
    out_reader.read_line(&mut line).await.unwrap();
    println!("{line}");
}

async fn accept_boards(reader: &mut BufReader<ReadHalf<'_>>, writer: &mut Stdout) {
    for _ in 0..12 {
        let mut line = String::new();
        reader.read_line(&mut line).await.unwrap();
        writer.write_all(line.as_bytes()).await.unwrap();
    }
}
