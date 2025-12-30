pub enum ProtoResponseStatus {
    Success,
    Error,
    Unknown,
}

impl From<u8> for ProtoResponseStatus {
    fn from(value: u8) -> Self {
        match value {
            b's' => ProtoResponseStatus::Success,
            b'e' => ProtoResponseStatus::Error,
            _ => ProtoResponseStatus::Unknown,
        }
    }
}
