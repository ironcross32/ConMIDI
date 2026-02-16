use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Sender},
};

use wxdragon::{ffi, prelude::*};

use crate::{StatusMessage, ui::ids::ID_UI_WAKE};

#[derive(Clone)]
pub struct UiWaker {
    frame_ptr: usize,
    pending: Arc<AtomicBool>,
    alive: Arc<AtomicBool>,
}

impl UiWaker {
    pub fn new(frame: &Frame, alive: Arc<AtomicBool>) -> Self {
        Self {
            frame_ptr: frame.handle_ptr() as usize,
            pending: Arc::new(AtomicBool::new(false)),
            alive,
        }
    }

    pub fn wake(&self) {
        if !self.pending.swap(true, Ordering::SeqCst) {
            if !self.alive.load(Ordering::SeqCst) {
                return;
            }
            let handle = self.frame_ptr as *mut ffi::wxd_Window_t;
            if handle.is_null() {
                return;
            }
            unsafe { ffi::wxd_Window_PostMenuCommand(handle, ID_UI_WAKE) };
        }
    }

    pub fn reset(&self) {
        self.pending.store(false, Ordering::SeqCst);
    }
}

/// Wraps a `Sender<StatusMessage>` with a `UiWaker` so the UI thread is
/// woken whenever a status update is sent from the background thread.
#[derive(Clone)]
pub struct StatusSender {
    tx: Sender<StatusMessage>,
    waker: UiWaker,
}

impl StatusSender {
    pub fn new(tx: Sender<StatusMessage>, waker: UiWaker) -> Self {
        Self { tx, waker }
    }

    pub fn send(&self, msg: StatusMessage) -> Result<(), mpsc::SendError<StatusMessage>> {
        let result = self.tx.send(msg);
        self.waker.wake();
        result
    }
}
