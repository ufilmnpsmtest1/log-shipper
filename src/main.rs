//! Contoso Log Shipper: reads audit events from standard input, stamps
//! them, and writes them as JSON lines for the log store. PSM
//! demonstration code.

use std::io::{self, BufRead, Write};

use log::warn;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct AuditEvent {
    service: String,
    action: String,
    subject: String,
}

#[derive(Debug, Serialize)]
struct ShippedEvent<'a> {
    service: &'a str,
    action: &'a str,
    subject: &'a str,
    shipped_at: i64,
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();

    for line in stdin.lock().lines() {
        let line = line?;
        match serde_json::from_str::<AuditEvent>(&line) {
            Ok(event) => {
                let shipped = ShippedEvent {
                    service: &event.service,
                    action: &event.action,
                    subject: &event.subject,
                    shipped_at: time::get_time().sec,
                };
                writeln!(stdout, "{}", serde_json::to_string(&shipped)?)?;
            }
            Err(error) => warn!("skipped a line that is not an audit event: {error}"),
        }
    }

    Ok(())
}
