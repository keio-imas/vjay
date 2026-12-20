use super::beat::{Beat, Beats};
use std::{
    io::{self, ErrorKind},
    net::{Ipv4Addr, UdpSocket},
    sync::{Arc, Mutex, Weak},
    thread,
    time::{Duration, Instant},
};

pub(super) type Snapshot = Result<Beats, Arc<str>>;
pub(super) type Feed = Arc<Mutex<Snapshot>>;

#[derive(Clone, Default)]
pub(super) struct Receiver(Arc<Mutex<Weak<Mutex<Snapshot>>>>);
impl Receiver {
    pub fn subscribe(&self) -> Feed {
        let mut shared = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(feed) = shared.upgrade() {
            return feed;
        }
        let feed = Arc::new(Mutex::new(Err("Opening UDP 50001".into())));
        *shared = Arc::downgrade(&feed);
        let weak = shared.clone();
        if let Err(error) = thread::Builder::new()
            .name("pro-dj-link".into())
            .spawn(move || listen(weak))
        {
            *feed.lock().unwrap() = Err(error.to_string().into());
        }
        feed
    }
}

fn listen(feed: Weak<Mutex<Snapshot>>) {
    while feed.strong_count() > 0 {
        let result = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 50001))
            .and_then(|socket| receive(&socket, &feed));
        let Err(error) = result else {
            return;
        };
        if let Some(state) = feed.upgrade() {
            *state.lock().unwrap() = Err(format!("UDP 50001: {error}").into());
        }
        thread::sleep(Duration::from_secs(1));
    }
}

pub(super) fn receive(socket: &UdpSocket, feed: &Weak<Mutex<Snapshot>>) -> io::Result<()> {
    socket.set_read_timeout(Some(Duration::from_millis(100)))?;
    let mut buf = [0u8; 2048];
    let mut beats = Beats::default();
    if let Some(state) = feed.upgrade() {
        *state.lock().unwrap() = Ok(beats);
    }
    while feed.strong_count() > 0 {
        let len = match socket.recv_from(&mut buf) {
            Ok((len, _)) => len,
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::Interrupted | ErrorKind::TimedOut | ErrorKind::WouldBlock
                ) =>
            {
                continue;
            }
            Err(e) => return Err(e),
        };
        if let Some(beat) = Beat::parse(&buf[..len], Instant::now()) {
            beats.record(beat);
            if let Some(state) = feed.upgrade() {
                *state.lock().unwrap() = Ok(beats);
            }
        }
    }
    Ok(())
}
