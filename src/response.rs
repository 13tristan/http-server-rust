pub struct ResponseHeader {
    pub request_line: String,
    pub content_type: String,
    pub body: String,
}

impl ResponseHeader {
    pub fn format(&self) -> String {
        let message = format!(
            "{}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n{}",
            self.request_line,
            self.content_type,
            self.body.len(),
            self.body
        );
        message
    }
}

mod test {
    #[test]
    fn test_format() {
        let header = crate::ResponseHeader {
            request_line: "HTTP/1.1 200 OK".to_string(),
            content_type: "text/plain".to_string(),
            body: String::from("Hello From server"),
        };
        assert_eq!(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\nHello From server",
                header.body.len()
            ),
            header.format()
        )
    }
}
