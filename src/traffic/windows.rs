//! Windows TCP Extended Statistics, queried for established IPv4 and IPv6
//! endpoints only. No driver, packet payloads or persistent tracing session.
use super::{Batch, Bytes};
use crate::i18n::text as tr;
use netstat2::{ProtocolSocketInfo, SocketInfo, TcpState};
use std::collections::HashSet;
use std::net::{Ipv6Addr, SocketAddr};
use windows_sys::Win32::{
    Foundation::{ERROR_ACCESS_DENIED, ERROR_SUCCESS},
    NetworkManagement::IpHelper::*,
    Networking::WinSock::{IN6_ADDR, IN6_ADDR_0},
};

pub(super) type Id = (SocketAddr, SocketAddr);

#[derive(Default)]
pub(crate) struct Source {
    enabled: HashSet<Id>,
}

enum Row {
    V4(MIB_TCPROW_LH),
    V6(MIB_TCP6ROW),
}

fn ipv6(ip: Ipv6Addr) -> IN6_ADDR {
    IN6_ADDR {
        u: IN6_ADDR_0 { Byte: ip.octets() },
    }
}

impl Row {
    fn new((local, remote): Id) -> Option<Self> {
        match (local, remote) {
            (SocketAddr::V4(a), SocketAddr::V4(b)) => Some(Self::V4(MIB_TCPROW_LH {
                Anonymous: MIB_TCPROW_LH_0 {
                    State: MIB_TCP_STATE_ESTAB,
                },
                dwLocalAddr: u32::from_ne_bytes(a.ip().octets()),
                dwRemoteAddr: u32::from_ne_bytes(b.ip().octets()),
                dwLocalPort: a.port().to_be() as u32,
                dwRemotePort: b.port().to_be() as u32,
            })),
            (SocketAddr::V6(a), SocketAddr::V6(b)) => Some(Self::V6(MIB_TCP6ROW {
                State: MIB_TCP_STATE_ESTAB,
                LocalAddr: ipv6(*a.ip()),
                RemoteAddr: ipv6(*b.ip()),
                dwLocalScopeId: a.scope_id(),
                dwRemoteScopeId: b.scope_id(),
                dwLocalPort: a.port().to_be() as u32,
                dwRemotePort: b.port().to_be() as u32,
            })),
            _ => None,
        }
    }

    fn set(&self, enable: bool) -> u32 {
        let options = TCP_ESTATS_DATA_RW_v0 {
            EnableCollection: enable,
        };
        let rw = std::ptr::addr_of!(options).cast();
        let size = size_of_val(&options) as u32;
        // SAFETY: TcpConnectionEstatsData takes exactly TCP_ESTATS_DATA_RW_v0.
        unsafe {
            match self {
                Self::V4(row) => {
                    SetPerTcpConnectionEStats(row, TcpConnectionEstatsData, rw, 0, size, 0)
                }
                Self::V6(row) => {
                    SetPerTcp6ConnectionEStats(row, TcpConnectionEstatsData, rw, 0, size, 0)
                }
            }
        }
    }

    fn read(&self) -> Result<Option<Bytes>, u32> {
        let mut options = TCP_ESTATS_DATA_RW_v0::default();
        let mut values = TCP_ESTATS_DATA_ROD_v0::default();
        let rw = std::ptr::addr_of_mut!(options).cast();
        let rod = std::ptr::addr_of_mut!(values).cast();
        let rw_size = size_of_val(&options) as u32;
        let rod_size = size_of_val(&values) as u32;
        // SAFETY: the two version-0 output buffers are disjoint, aligned and
        // live for the duration of the query. No static data are requested.
        let code = unsafe {
            match self {
                Self::V4(row) => GetPerTcpConnectionEStats(
                    row,
                    TcpConnectionEstatsData,
                    rw,
                    0,
                    rw_size,
                    std::ptr::null_mut(),
                    0,
                    0,
                    rod,
                    0,
                    rod_size,
                ),
                Self::V6(row) => GetPerTcp6ConnectionEStats(
                    row,
                    TcpConnectionEstatsData,
                    rw,
                    0,
                    rw_size,
                    std::ptr::null_mut(),
                    0,
                    0,
                    rod,
                    0,
                    rod_size,
                ),
            }
        };
        if code != ERROR_SUCCESS {
            return Err(code);
        }
        Ok(options.EnableCollection.then_some(Bytes {
            received: values.DataBytesIn,
            sent: values.DataBytesOut,
        }))
    }
}

fn endpoints(sockets: &[SocketInfo]) -> impl Iterator<Item = (u32, Id)> {
    sockets.iter().filter_map(|socket| {
        let ProtocolSocketInfo::Tcp(tcp) = &socket.protocol_socket_info else {
            return None;
        };
        let [pid] = socket.associated_pids.as_slice() else {
            return None;
        };
        if tcp.state != TcpState::Established || *pid == 0 {
            return None;
        }
        let id = (
            SocketAddr::new(tcp.local_addr, tcp.local_port),
            SocketAddr::new(tcp.remote_addr, tcp.remote_port),
        );
        Some((*pid, id))
    })
}

impl Source {
    pub(crate) fn enable_current(&mut self, sockets: &[SocketInfo]) {
        // The helper only needs to configure new connections. Leave sampling
        // and rate calculation to the unprivileged process.
        let mut active = HashSet::with_capacity(self.enabled.len());
        for (_, id) in endpoints(sockets) {
            if self.enabled.contains(&id)
                || Row::new(id).is_some_and(|row| {
                    matches!(row.read(), Ok(None)) && row.set(true) == ERROR_SUCCESS
                })
            {
                active.insert(id);
            }
        }
        self.enabled = active;
    }

    pub(super) fn read(&mut self, sockets: &[SocketInfo]) -> Option<Batch> {
        let mut batch = Batch::new();
        let mut active = HashSet::with_capacity(self.enabled.len());
        let mut denied = false;
        for (pid, id) in endpoints(sockets) {
            let Some(row) = Row::new(id) else { continue };
            if self.enabled.contains(&id) {
                active.insert(id);
            }
            let data = match row.read() {
                Ok(Some(data)) => Some(data),
                Ok(None) if !denied => match row.set(true) {
                    ERROR_SUCCESS => {
                        active.insert(id);
                        row.read().ok().flatten()
                    }
                    ERROR_ACCESS_DENIED => {
                        denied = true;
                        None
                    }
                    _ => None,
                },
                Err(ERROR_ACCESS_DENIED) => {
                    denied = true;
                    None
                }
                _ => None,
            };
            if let Some(data) = data {
                batch.counters.push((pid, id, data));
            }
        }
        self.enabled = active;
        if denied {
            batch.warning = Some(tr::tcp_admin());
        }
        Some(batch)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        // Leave counters that were already active before Tasker alone.
        for id in self.enabled.drain() {
            if let Some(row) = Row::new(id) {
                row.set(false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "queries Windows TCP statistics for one local test connection, without elevation"]
    fn loopback_counter_or_explicit_access_denied() {
        use netstat2::{AddressFamilyFlags, ProtocolFlags, get_sockets_info};
        use std::{
            io::{Read, Write},
            net::{TcpListener, TcpStream},
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = listener.local_addr().unwrap();
        let mut writer = TcpStream::connect(server).unwrap();
        let mut reader = listener.accept().unwrap().0;
        let client = writer.local_addr().unwrap();
        let mut sockets = get_sockets_info(AddressFamilyFlags::IPV4, ProtocolFlags::TCP).unwrap();
        sockets.retain(|s| {
            s.associated_pids == [std::process::id()] && s.local_port() == client.port()
        });
        let mut source = Source::default();
        let batch = source.read(&sockets).unwrap();
        assert_eq!(
            endpoints(&sockets).next(),
            Some((std::process::id(), (client, server)))
        );
        if batch.warning == Some(tr::tcp_admin()) {
            assert!(batch.counters.is_empty());
            println!("Windows requires administrator approval for TCP counters.");
            return;
        }
        let before = batch.counters.first().expect("missing initial counter").2;
        writer.write_all(&[5u8; 4096]).unwrap();
        reader.read_exact(&mut [0u8; 4096]).unwrap();
        let after = source.read(&sockets).unwrap().counters[0].2;
        assert!(after.sent >= before.sent + 4096);
        println!("Read at least 4096 transmitted bytes.");
    }

    #[test]
    fn both_ip_versions_use_network_byte_order() {
        let Row::V4(row) = Row::new((
            "127.0.0.1:8080".parse().unwrap(),
            "127.0.0.1:443".parse().unwrap(),
        ))
        .unwrap() else {
            panic!()
        };
        assert_eq!(row.dwLocalAddr.to_ne_bytes(), [127, 0, 0, 1]);
        assert_eq!(row.dwLocalPort, 8080u16.to_be() as u32);
        let Row::V6(row) =
            Row::new(("[::1]:8080".parse().unwrap(), "[::1]:443".parse().unwrap())).unwrap()
        else {
            panic!()
        };
        assert_eq!(row.dwRemotePort, 443u16.to_be() as u32);
    }
}
