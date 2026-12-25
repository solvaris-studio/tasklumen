//! Sends a report about a crash.

use super::{FetchError, http};
use crate::report::Report;
use std::time::Duration;

/// The whole report fits into one packet.
const TIME: Duration = Duration::from_secs(60);

/// Sends the report to the address of a server, exactly as its text says. It takes up to a minute,
/// so the app does it on a thread of its own, and only after the user has agreed.
pub fn send(server: &str, report: &Report) -> Result<(), FetchError> {
    http::post(server, report.to_string(), TIME)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win::http::tests::{TestServer, reply};

    /// What the question shows is what arrives.
    #[test]
    fn the_server_gets_the_text_of_the_report() {
        let text = r#"{"format":1,"version":"0.1.0","arch":"x64","windows":"26100.4652","module":"ntdll.dll","offset":7}"#;
        let report = Report::parse(text).unwrap();
        let server = TestServer::new(|_, stream| reply(stream, "204 No Content", b""));
        let address = format!("{}/v1/crashes", server.address);
        assert_eq!(send(&address, &report), Ok(()));
        assert_eq!(server.bodies(), [text]);
        assert_eq!(server.paths(), ["/v1/crashes"]);
    }
}
