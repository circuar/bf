use std::collections::HashMap;
use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

use bf_core::{create_filter, FilterInstance, FilterKind};
use bf_protocol::{parse_request_line, Request, Response};

#[derive(Default)]
struct Session {
    current_filter: Option<String>,
}

#[derive(Default)]
struct ServerState {
    filters: HashMap<String, FilterInstance>,
}

fn parse_usize(arg: Option<&String>, default: usize) -> usize {
    arg.and_then(|s| s.parse::<usize>().ok()).unwrap_or(default)
}

fn handle_request(req: Request, session: &mut Session, state: &mut ServerState) -> Response {
    let command = req.command.to_ascii_uppercase();

    match command.as_str() {
        "PING" => Response::ok(req.seq, 0, "pong"),
        "HELP" => Response::ok(
            req.seq,
            0,
            "CREATE name KIND [bits] [k] [layer_capacity] | USE name | ADD key | EXISTS key | REMOVE key | CLEAR | DROP name | LIST | PING | QUIT",
        ),
        "CREATE" => {
            if req.args.len() < 2 {
                return Response::err(req.seq, 1, "usage: CREATE name KIND [bits] [k] [layer_capacity]");
            }

            let name = req.args[0].clone();
            if state.filters.contains_key(&name) {
                return Response::err(req.seq, 3, "filter already exists");
            }

            let kind = match FilterKind::parse(&req.args[1]) {
                Some(kind) => kind,
                None => return Response::err(req.seq, 5, "unsupported filter kind"),
            };

            let bits = parse_usize(req.args.get(2), 2048);
            let k = parse_usize(req.args.get(3), 3);
            let layer_capacity = parse_usize(req.args.get(4), 1024);

            state
                .filters
                .insert(name.clone(), create_filter(kind, bits, k, layer_capacity));

            Response::ok(req.seq, 0, format!("created {}", name))
        }
        "USE" => {
            if req.args.len() != 1 {
                return Response::err(req.seq, 1, "usage: USE name");
            }
            let name = &req.args[0];
            if state.filters.contains_key(name) {
                session.current_filter = Some(name.clone());
                Response::ok(req.seq, 0, format!("selected {}", name))
            } else {
                Response::err(req.seq, 2, "filter not found")
            }
        }
        "ADD" => {
            if req.args.len() != 1 {
                return Response::err(req.seq, 1, "usage: ADD key");
            }
            let Some(name) = session.current_filter.as_ref() else {
                return Response::err(req.seq, 4, "no selected filter");
            };
            let Some(filter) = state.filters.get_mut(name) else {
                session.current_filter = None;
                return Response::err(req.seq, 2, "filter not found");
            };

            filter.insert(req.args[0].as_bytes());
            Response::ok(req.seq, 0, "added")
        }
        "EXISTS" => {
            if req.args.len() != 1 {
                return Response::err(req.seq, 1, "usage: EXISTS key");
            }
            let Some(name) = session.current_filter.as_ref() else {
                return Response::err(req.seq, 4, "no selected filter");
            };
            let Some(filter) = state.filters.get(name) else {
                session.current_filter = None;
                return Response::err(req.seq, 2, "filter not found");
            };

            let found = filter.contains(req.args[0].as_bytes());
            if found {
                Response::ok(req.seq, 0, "maybe")
            } else {
                Response::ok(req.seq, 0, "absent")
            }
        }
        "REMOVE" => {
            if req.args.len() != 1 {
                return Response::err(req.seq, 1, "usage: REMOVE key");
            }
            let Some(name) = session.current_filter.as_ref() else {
                return Response::err(req.seq, 4, "no selected filter");
            };
            let Some(filter) = state.filters.get_mut(name) else {
                session.current_filter = None;
                return Response::err(req.seq, 2, "filter not found");
            };

            if filter.remove(req.args[0].as_bytes()) {
                Response::ok(req.seq, 0, "removed")
            } else {
                Response::err(req.seq, 6, "remove is only supported by counting bloom filters")
            }
        }
        "CLEAR" => {
            let Some(name) = session.current_filter.as_ref() else {
                return Response::err(req.seq, 4, "no selected filter");
            };
            let Some(filter) = state.filters.get_mut(name) else {
                session.current_filter = None;
                return Response::err(req.seq, 2, "filter not found");
            };

            filter.clear();
            Response::ok(req.seq, 0, "cleared")
        }
        "DROP" => {
            if req.args.len() != 1 {
                return Response::err(req.seq, 1, "usage: DROP name");
            }
            let name = req.args[0].clone();
            if state.filters.remove(&name).is_some() {
                if session.current_filter.as_deref() == Some(name.as_str()) {
                    session.current_filter = None;
                }
                Response::ok(req.seq, 0, format!("dropped {}", name))
            } else {
                Response::err(req.seq, 2, "filter not found")
            }
        }
        "LIST" => {
            let mut records = state
                .filters
                .iter()
                .map(|(name, filter)| filter.list_record(name))
                .collect::<Vec<_>>();
            records.sort();
            let message = if records.is_empty() {
                "empty".to_string()
            } else {
                records.join("|")
            };
            Response::ok(req.seq, 0, message)
        }
        "CURRENT" => {
            let current = session
                .current_filter
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("none");
            Response::ok(req.seq, 0, current)
        }
        "QUIT" => Response::ok(req.seq, 0, "bye"),
        _ => Response::err(req.seq, 1, "unknown command"),
    }
}

fn handle_client(stream: TcpStream, state: &mut ServerState) -> io::Result<()> {
    let peer = stream.peer_addr().ok();
    if let Some(addr) = peer {
        eprintln!("client connected: {}", addr);
    }

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;
    let mut session = Session::default();

    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        if line.trim().is_empty() {
            continue;
        }

        let response = match parse_request_line(&line) {
            Ok(req) => {
                let is_quit = req.command.eq_ignore_ascii_case("QUIT");
                let resp = handle_request(req, &mut session, state);
                writer.write_all(resp.to_line().as_bytes())?;
                writer.flush()?;
                if is_quit {
                    break;
                }
                continue;
            }
            Err(err) => Response::err(0, 1, err),
        };

        writer.write_all(response.to_line().as_bytes())?;
        writer.flush()?;
    }

    if let Some(addr) = peer {
        eprintln!("client disconnected: {}", addr);
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let addr = env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:7878".to_string());

    let listener = TcpListener::bind(&addr)?;
    println!("bf-server listening on {}", addr);

    let mut state = ServerState::default();

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                if let Err(err) = handle_client(stream, &mut state) {
                    eprintln!("client error: {}", err);
                }
            }
            Err(err) => {
                eprintln!("accept error: {}", err);
            }
        }
    }

    Ok(())
}
