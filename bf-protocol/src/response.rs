#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResponseStatus {
    Ok,
    Err,
}

#[derive(Clone, Debug)]
pub struct Response {
    pub seq: u64,
    pub status: ResponseStatus,
    pub code: u16,
    pub message: String,
}

impl Response {
    pub fn ok(seq: u64, code: u16, message: impl Into<String>) -> Self {
        Self {
            seq,
            status: ResponseStatus::Ok,
            code,
            message: message.into(),
        }
    }

    pub fn err(seq: u64, code: u16, message: impl Into<String>) -> Self {
        Self {
            seq,
            status: ResponseStatus::Err,
            code,
            message: message.into(),
        }
    }

    pub fn to_line(&self) -> String {
        let status = match self.status {
            ResponseStatus::Ok => "OK",
            ResponseStatus::Err => "ERR",
        };
        format!("{} {} {} {}\n", self.seq, status, self.code, self.message)
    }
}

pub fn parse_response_line(line: &str) -> Result<Response, String> {
    let line = line.trim_end_matches(['\r', '\n']);
    let mut parts = line.splitn(4, ' ');
    let seq = parts
        .next()
        .ok_or_else(|| "missing response sequence".to_string())?
        .parse::<u64>()
        .map_err(|_| "invalid response sequence".to_string())?;
    let status = match parts.next().ok_or_else(|| "missing response status".to_string())? {
        "OK" => ResponseStatus::Ok,
        "ERR" => ResponseStatus::Err,
        _ => return Err("invalid response status".to_string()),
    };
    let code = parts
        .next()
        .ok_or_else(|| "missing response code".to_string())?
        .parse::<u16>()
        .map_err(|_| "invalid response code".to_string())?;
    let message = parts.next().unwrap_or("").to_string();

    Ok(Response {
        seq,
        status,
        code,
        message,
    })
}
