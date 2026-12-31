use super::{Batch, nettop};
use crate::{i18n::text as tr, probe};
use netstat2::SocketInfo;
use std::process::Command;
use std::sync::mpsc::{self, Receiver, TryRecvError};

pub(super) type Id = ();
#[derive(Default)]
pub(super) struct Source {
    pending: Option<Receiver<Batch>>,
}

impl Source {
    pub(super) fn read(&mut self, _: &[SocketInfo]) -> Option<Batch> {
        let batch = match self.pending.take() {
            Some(receiver) => match receiver.try_recv() {
                Ok(data) => Some(data),
                Err(TryRecvError::Empty) => {
                    self.pending = Some(receiver);
                    return None;
                }
                Err(TryRecvError::Disconnected) => None,
            },
            None => None,
        };
        // One bounded snapshot at a time. Never block the CPU/IO sampler on nettop.
        let (send, receive) = mpsc::channel();
        self.pending = Some(receive);
        std::thread::spawn(move || {
            let output = probe::text(
                Command::new("/usr/bin/nettop").args([
                    "-P",
                    "-n",
                    "-x",
                    "-L",
                    "1",
                    "-J",
                    "bytes_in,bytes_out",
                ]),
                3,
            );
            let mut next = Batch::new();
            if let Ok(rows) = output {
                next.counters.extend(
                    rows.lines()
                        .filter_map(nettop::row)
                        .map(|(pid, counters)| (pid, (), counters)),
                );
            }
            if next.counters.is_empty() {
                next.warning = Some(tr::nettop_unavailable());
            }
            let _ = send.send(next);
        });
        batch
    }
}
