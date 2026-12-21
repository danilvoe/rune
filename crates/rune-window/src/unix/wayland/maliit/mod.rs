//! Aurora OS on-screen keyboard bridge (Maliit private peer-to-peer D-Bus).
//!
//! Aurora's compositor has no `zwp_text_input_manager_v3`; the system Maliit keyboard is driven by
//! an application-side peer D-Bus client instead. This module is only activated on Aurora OS when
//! the v3 manager is absent, so regular Wayland and other platforms keep their existing IME path.

mod client;
mod machine;
#[cfg(test)]
mod tests;

use std::os::fd::{AsRawFd, RawFd};

use rune_dbus::{TryRecv, WakeReceiver, WakeSender};

pub(crate) use machine::{
    MaliitCommand, MaliitEvent, MaliitTarget, maliit_sync_needed,
};

/// Main-thread handle for the Maliit worker thread.
pub(crate) struct MaliitBridge {
    tx: WakeSender<MaliitCommand>,
    rx: WakeReceiver<MaliitEvent>,
}

impl MaliitBridge {
    /// Spawns the D-Bus worker lazily when the first IME state change arrives on Aurora.
    pub(crate) fn start() -> Option<Self> {
        let (tx, rx) = client::spawn()?;
        Some(Self { tx, rx })
    }

    /// Queues a state update for the worker thread without blocking the frame loop.
    pub(crate) fn send(&self, command: MaliitCommand) {
        if self.tx.send(command).is_err() {
            // Worker exited; the next IME sync will start a new bridge.
        }
    }

    /// Pollable worker-event descriptor for the Wayland `poll(2)` loop.
    pub(crate) fn poll_fd(&self) -> RawFd {
        self.rx.as_fd().as_raw_fd()
    }

    /// Drains worker events into `out`; returns `false` once the worker closed its channel.
    pub(crate) fn drain(&self, out: &mut Vec<MaliitEvent>) -> bool {
        self.rx.clear_wakeup();
        for _ in 0..64 {
            match self.rx.try_recv() {
                TryRecv::Item(event) => out.push(event),
                TryRecv::Empty => return true,
                TryRecv::Closed => return false,
            }
        }
        self.rx.rearm_wakeup();
        true
    }
}
