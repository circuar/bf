#[derive(Clone, Debug)]
pub struct Request {
    pub seq: u64,
    pub command: String,
    pub args: Vec<String>,
}

pub fn parse_request_line(line: &str) -> Result<Request, String> {
    let line = line.trim();
    if line.is_empty() {
        return Err("empty request".to_string());
    }

    let mut parts = line.split_whitespace();
    let seq_str = parts.next().ok_or_else(|| "missing sequence".to_string())?;
    let command = parts.next().ok_or_else(|| "missing command".to_string())?;
    let seq = seq_str
        .parse::<u64>()
        .map_err(|_| "invalid sequence".to_string())?;
    let args = parts.map(|s| s.to_string()).collect::<Vec<_>>();

    Ok(Request {
        seq,
        command: command.to_string(),
        args,
    })
}
