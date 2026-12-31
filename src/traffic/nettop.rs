use super::Bytes;

// Read from the right: process names may themselves contain dots and commas.
pub(super) fn row(line: &str) -> Option<(u32, Bytes)> {
    let mut fields = line.trim().trim_end_matches(',').rsplitn(3, ',');
    let sent = fields.next()?.trim().parse().ok()?;
    let received = fields.next()?.trim().parse().ok()?;
    let name = fields.next()?.trim().trim_matches('"');
    let pid = name.rsplit_once('.')?.1.parse().ok()?;
    Some((pid, Bytes { received, sent }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_process_rows_and_skips_headers() {
        assert!(row(",bytes_in,bytes_out,").is_none());
        let (pid, bytes) = row("Example.app, helper.893,14235,5234,").unwrap();
        assert_eq!((pid, bytes.received, bytes.sent), (893, 14235, 5234));
        assert!(row("bad,42,10").is_none());
    }
}
