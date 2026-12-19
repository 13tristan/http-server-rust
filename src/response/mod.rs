use crate::response::content_types::ContentTypes;
use crate::response::response_code::ResponseCode;
pub mod content_types;
pub mod response_code;

pub struct ResponseHeader {
    pub response_type: ResponseCode,
    pub request_line: String,
    pub content_type: ContentTypes,
    pub body: String,
}

impl ResponseHeader {
    pub fn new() -> Self {
        Self {
            response_type: ResponseCode::Ok,
            request_line: String::from("HTTP/1.1"),
            content_type: ContentTypes::Text,
            body: String::from(""),
        }
    }
    pub fn response_code(mut self, http_code: ResponseCode) -> Self {
        self.response_type = http_code;
        self
    }

    pub fn content_type(mut self, content_type: ContentTypes) -> Self {
        self.content_type = content_type;
        self
    }

    pub fn body(mut self, body: String) -> Self {
        self.body = body;
        self
    }

    /** This will format the constructed ResponseHeader into a proper
    http header response
    */
    // HTTP/1.1 200 OK
    //Content-Type text/plain
    //Content-Length: 0
    pub fn format(&self) -> String {
        let (status_code, status_message) = response_type(&self.response_type);

        let content_type = content_type(&self.content_type);

        let header = format!(
            "{} {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n{}",
            self.request_line,
            status_code,
            status_message,
            content_type,
            self.body.len(),
            self.body
        );
        header
    }
}

fn response_type(response_type: &ResponseCode) -> (u16, String) {
    let (status_code, status_message) = match response_type {
        ResponseCode::Ok => (200, "Ok"),
        ResponseCode::NotFound => (404, "Not Found"),
        ResponseCode::InternalServerError => (500, "Internal Server Error"),
    };

    (status_code, status_message.to_string())
}

fn content_type(ct: &ContentTypes) -> String {
    let ct = match ct {
        ContentTypes::Text => "text/plain",
        ContentTypes::Html => "text/html",
        ContentTypes::Json => "application/json",
    };

    ct.to_string()
}

mod test {
    #[test]
    fn test_format() {
        let header = crate::ResponseHeader::new()
            .response_code(crate::response::ResponseCode::Ok)
            .content_type(crate::response::ContentTypes::Text)
            .body(String::from("hello"))
            .format();

        assert_eq!(
            "HTTP/1.1 200 Ok\r\nContent-Type: text/plain\r\nContent-Length: 5\r\n\r\nhello",
            header
        )
    }
}
