use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

use bf_protocol::{parse_response_line, ResponseStatus};

struct Connection {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    seq: u64,
}

impl Connection {
    fn connect(addr: &str) -> io::Result<Self> {
        let stream = TcpStream::connect(addr)?;
        stream.set_nodelay(true)?;
        let reader = BufReader::new(stream.try_clone()?);
        Ok(Self {
            reader,
            writer: stream,
            seq: 1,
        })
    }

    fn send_line(&mut self, line: &str) -> io::Result<String> {
        let payload = format!("{} {}\n", self.seq, line.trim());
        self.writer.write_all(payload.as_bytes())?;
        self.writer.flush()?;

        let mut resp_line = String::new();
        self.reader.read_line(&mut resp_line)?;
        self.seq = self.seq.saturating_add(1);
        Ok(resp_line)
    }

    fn close(&mut self) {
        let _ = self.send_line("QUIT");
    }
}

fn print_help() {
    println!("local commands:");
    println!("  connect <host> <port> | connect <host:port>");
    println!("  disconnect");
    println!("  help");
    println!("  exit");
    println!("server commands:");
    println!("  CREATE name KIND [bits] [k] [layer_capacity]");
    println!("  USE name");
    println!("  ADD key");
    println!("  EXISTS key");
    println!("  REMOVE key");
    println!("  CLEAR");
    println!("  DROP name");
    println!("  LIST");
    println!("  CURRENT");
    println!("  PING");
    println!("  QUIT");
    println!("tip: you can also prefix server commands with `bf `, for example `bf CREATE mybf BASIC`");
}

fn connect_addr(parts: &[&str]) -> Option<String> {
    match parts {
        [host, port] => Some(format!("{}:{}", host, port)),
        [addr] => Some((*addr).to_string()),
        _ => None,
    }
}

fn main() -> io::Result<()> {
    let _ = env::args().nth(1);

    let stdin = io::stdin();
    let mut line_reader = stdin.lock();
    let mut conn: Option<Connection> = None;

    print_help();
    loop {
        print!("bf> ");
        io::stdout().flush()?;

        let mut line = String::new();
        if line_reader.read_line(&mut line)? == 0 {
            break;
        }

        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        let lower = input.to_ascii_lowercase();

        if lower == "help" {
            print_help();
            continue;
        }

        if lower == "exit" || lower == "quit" {
            if let Some(mut c) = conn.take() {
                c.close();
            }
            break;
        }

        if lower.starts_with("connect ") {
            let rest = input[8..].trim();
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let Some(addr) = connect_addr(&parts) else {
                println!("usage: connect <host> <port> | connect <host:port>");
                continue;
            };

            match Connection::connect(&addr) {
                Ok(connection) => {
                    conn = Some(connection);
                    println!("connected to {}", addr);
                }
                Err(err) => {
                    println!("connect failed: {}", err);
                }
            }
            continue;
        }

        if lower == "disconnect" {
            if let Some(mut c) = conn.take() {
                c.close();
                println!("disconnected");
            } else {
                println!("not connected");
            }
            continue;
        }

        let Some(connection) = conn.as_mut() else {
            println!("not connected, use `connect <host> <port>` first");
            continue;
        };

        let server_cmd = if input.to_ascii_lowercase().starts_with("bf ") {
            input[3..].trim()
        } else {
            input
        };

        match connection.send_line(server_cmd) {
            Ok(resp_line) => match parse_response_line(&resp_line) {
                Ok(resp) => {
                    match resp.status {
                        ResponseStatus::Ok => {
                            println!("[ok:{}] {}", resp.code, resp.message);
                        }
                        ResponseStatus::Err => {
                            println!("[err:{}] {}", resp.code, resp.message);
                        }
                    }
                }
                Err(err) => {
                    println!("protocol parse error: {}", err);
                }
            },
            Err(err) => {
                println!("send failed: {}", err);
            }
        }
    }

    Ok(())
}
