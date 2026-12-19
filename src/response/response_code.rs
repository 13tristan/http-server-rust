#[derive(Debug, Clone)]
pub enum ResponseCode {
    Ok, // 200
    NotFound,
    InternalServerError,
}
