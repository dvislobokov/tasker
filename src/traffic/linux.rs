//! INET_DIAG_INFO supplies TCP_INFO for the same socket inodes netstat2
//! already attributed to processes. No helper, packet capture or root service.
use super::{Batch, Bytes};
use crate::i18n::text as tr;
use netstat2::{ProtocolSocketInfo, SocketInfo, TcpState};
use std::collections::HashMap;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

pub(super) type Id = u32;
#[derive(Default)]
pub(super) struct Source;

impl Source {
    pub(super) fn read(&mut self, sockets: &[SocketInfo]) -> Option<Batch> {
        let mut batch = Batch::new();
        let mut owners = HashMap::new();
        let mut families = [false; 2];
        for socket in sockets {
            if let ProtocolSocketInfo::Tcp(tcp) = &socket.protocol_socket_info
                && tcp.state == TcpState::Established
                && socket.inode != 0
                && let [pid] = socket.associated_pids.as_slice()
            {
                owners.insert(socket.inode, *pid);
                families[usize::from(tcp.local_addr.is_ipv6())] = true;
            }
        }
        for (needed, family) in families.into_iter().zip([libc::AF_INET, libc::AF_INET6]) {
            let start = batch.counters.len();
            if needed && dump(family as u8, &owners, &mut batch).is_none() {
                // A truncated dump must not look like a complete per-PID total.
                batch.counters.truncate(start);
                batch.warning = Some(tr::tcp_unavailable());
            }
        }
        Some(batch)
    }
}

// Fixed UAPI prefixes from linux/netlink.h, linux/inet_diag.h and linux/tcp.h.
// Read bytes in native order instead of casting unaligned netlink attributes.
const HEADER: usize = 16;
const DIAG_MSG: usize = 72;
const SOCK_DIAG_BY_FAMILY: u16 = 20;
const INET_DIAG_INFO: u16 = 2;

fn dump(family: u8, owners: &HashMap<u32, u32>, batch: &mut Batch) -> Option<()> {
    let mut request = [0u8; HEADER + 56]; // nlmsghdr + inet_diag_req_v2
    let size = request.len() as u32;
    request[..4].copy_from_slice(&size.to_ne_bytes());
    request[4..6].copy_from_slice(&SOCK_DIAG_BY_FAMILY.to_ne_bytes());
    request[6..8].copy_from_slice(&((libc::NLM_F_REQUEST | libc::NLM_F_DUMP) as u16).to_ne_bytes());
    request[8..12].copy_from_slice(&1u32.to_ne_bytes());
    request[HEADER] = family;
    request[HEADER + 1] = libc::IPPROTO_TCP as u8;
    request[HEADER + 2] = 1 << (INET_DIAG_INFO - 1);
    request[HEADER + 4..HEADER + 8].copy_from_slice(&(1u32 << 1).to_ne_bytes()); // TCP_ESTABLISHED
    let mut buf = vec![0u8; 64 * 1024];
    // SAFETY: socket returns a new file descriptor owned by OwnedFd. The
    // kernel address has zero pid/groups. All buffers use their exact lengths.
    let fd = unsafe {
        let raw = libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_RAW | libc::SOCK_CLOEXEC,
            libc::NETLINK_INET_DIAG,
        );
        if raw < 0 {
            return None;
        }
        let fd = OwnedFd::from_raw_fd(raw);
        let mut kernel: libc::sockaddr_nl = std::mem::zeroed();
        kernel.nl_family = libc::AF_NETLINK as _;
        let timeout = libc::timeval {
            tv_sec: 0,
            tv_usec: 150_000,
        };
        if libc::setsockopt(
            raw,
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            std::ptr::addr_of!(timeout).cast(),
            size_of_val(&timeout) as _,
        ) != 0
            || libc::sendto(
                raw,
                request.as_ptr().cast(),
                request.len(),
                0,
                std::ptr::addr_of!(kernel).cast(),
                size_of_val(&kernel) as _,
            ) != size as isize
        {
            return None;
        }
        fd
    };
    loop {
        // SAFETY: the receive buffer is writable for buf.len() bytes.
        let n = unsafe {
            libc::recv(
                fd.as_raw_fd(),
                buf.as_mut_ptr().cast(),
                buf.len(),
                libc::MSG_TRUNC,
            )
        };
        if n <= 0 {
            return None;
        }
        let mut rest = buf.get(..n as usize)?;
        while rest.len() >= HEADER {
            let len = u32::from_ne_bytes(rest[..4].try_into().ok()?) as usize;
            let kind = u16::from_ne_bytes(rest[4..6].try_into().ok()?);
            let flags = u16::from_ne_bytes(rest[6..8].try_into().ok()?);
            if flags & libc::NLM_F_DUMP_INTR as u16 != 0 {
                return None;
            }
            let payload = rest.get(HEADER..len)?;
            match kind {
                // NLMSG_DONE can carry an errno even without NLMSG_ERROR.
                3 => return (payload.is_empty() || payload.starts_with(&[0; 4])).then_some(()),
                2 => return None,
                SOCK_DIAG_BY_FAMILY => {
                    if let Some((inode, bytes)) = counters(payload)
                        && let Some(&pid) = owners.get(&inode)
                    {
                        batch.counters.push((pid, inode, bytes));
                    }
                }
                _ => {}
            }
            rest = rest.get(len.next_multiple_of(4)..)?;
        }
    }
}

fn counters(payload: &[u8]) -> Option<(u32, Bytes)> {
    let inode = u32::from_ne_bytes(payload.get(68..DIAG_MSG)?.try_into().ok()?);
    let mut attrs = payload.get(DIAG_MSG..)?;
    while attrs.len() >= 4 {
        let len = u16::from_ne_bytes(attrs[..2].try_into().ok()?) as usize;
        let kind = u16::from_ne_bytes(attrs[2..4].try_into().ok()?);
        let body = attrs.get(4..len)?;
        if kind == INET_DIAG_INFO {
            // Kernels predating tcpi_bytes_sent don't expose both counters.
            return Some((
                inode,
                Bytes {
                    received: u64::from_ne_bytes(body.get(128..136)?.try_into().ok()?),
                    sent: u64::from_ne_bytes(body.get(200..208)?.try_into().ok()?),
                },
            ));
        }
        attrs = attrs.get(len.next_multiple_of(4)..)?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_short_netlink_attributes_and_reads_native_counters() {
        let mut msg = vec![0u8; DIAG_MSG + 4 + 208];
        msg[68..72].copy_from_slice(&7u32.to_ne_bytes());
        msg[72..74].copy_from_slice(&212u16.to_ne_bytes());
        msg[74..76].copy_from_slice(&INET_DIAG_INFO.to_ne_bytes());
        msg[204..212].copy_from_slice(&33u64.to_ne_bytes());
        msg[276..284].copy_from_slice(&90u64.to_ne_bytes());
        let (inode, value) = counters(&msg).unwrap();
        assert_eq!((inode, value.received, value.sent), (7, 33, 90));
        for n in 0..msg.len() {
            assert!(counters(&msg[..n]).is_none());
        }
        msg[72..74].fill(0);
        assert!(counters(&msg).is_none());
    }
    #[test]
    #[ignore = "requires a kernel exposing inet_diag and /proc"]
    fn kernel_reports_local_transfer_for_the_correct_pid() {
        use netstat2::{AddressFamilyFlags, ProtocolFlags, get_sockets_info};
        use std::{
            io::{Read, Write},
            net::{TcpListener, TcpStream},
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut writer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let mut reader = listener.accept().unwrap().0;
        writer.write_all(&[5u8; 4096]).unwrap();
        reader.read_exact(&mut [0u8; 4096]).unwrap();
        let sockets = get_sockets_info(AddressFamilyFlags::IPV4, ProtocolFlags::TCP).unwrap();
        let batch = Source.read(&sockets).unwrap();
        let ours = |port: u16| {
            let inode = sockets.iter()
                .find(|s| {
                    s.local_port() == port
                        && matches!(&s.protocol_socket_info, ProtocolSocketInfo::Tcp(t) if t.state == TcpState::Established)
                        && s.associated_pids.contains(&std::process::id())
                })
                .unwrap()
                .inode;
            batch
                .counters
                .iter()
                .find(|(pid, id, _)| *pid == std::process::id() && *id == inode)
                .unwrap()
                .2
        };
        assert!(ours(reader.local_addr().unwrap().port()).received >= 4096);
        assert!(ours(writer.local_addr().unwrap().port()).sent >= 4096);
    }
}
