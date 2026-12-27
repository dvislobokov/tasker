//! Verify actual endpoint and PID attribution without contacting an external host.
use std::net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket};
use std::time::{Duration, Instant};
use tasker::monitor::Monitor;

#[test]
fn identify_our_tcp_connection_and_udp_socket() -> anyhow::Result<()> {
    let local = (Ipv4Addr::LOCALHOST, 0);
    let listener = TcpListener::bind(local)?;
    let server = listener.local_addr()?;
    let client = TcpStream::connect(server)?;
    let (_accepted, peer) = listener.accept()?;
    let udp = UdpSocket::bind(local)?;
    assert_eq!(peer, client.local_addr()?);
    let (server, peer, udp_address) = (
        server.to_string(),
        peer.to_string(),
        udp.local_addr()?.to_string(),
    );

    let mut monitor = Monitor::new()?;
    let start = Instant::now();
    loop {
        let sample = monitor.sample();
        assert_eq!(sample.socket_error, None);
        let pid = std::process::id();
        let own = || sample.sockets.iter().filter(|s| s.pid == Some(pid));
        let tcp = own().any(|s| {
            s.protocol == "TCP"
                && s.local == server
                && s.remote.as_deref() == Some(peer.as_str())
                && s.connected
                && s.state == tasker::i18n::text::connected()
        });
        let datagram =
            own().any(|s| s.protocol == "UDP" && s.local == udp_address && s.remote.is_none());
        if tcp && datagram {
            assert_eq!(sample.by_pid(pid).unwrap().sockets as usize, own().count());
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "missing loopback endpoints for the test process (found TCP={tcp}, UDP={datagram})"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
