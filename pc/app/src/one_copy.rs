//! One copy of the app at a time. Opening the app again (the Start menu, the desktop
//! icon, "try without OBS", or Windows starting it while it already runs) brings the
//! running copy's window to the front instead of starting a second copy, which would
//! show a second tray icon and save over the first copy's settings.
//!
//! The first copy listens on 127.0.0.1 only; a later copy says "open" there and ends.
//! Nothing leaves this PC. If another program holds the port, the app starts as before.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

/// The port the running copy listens on, next to the OBS panel's (47821).
pub const PORT: u16 = 47822;

const ASK: &str = "deck-app: show your window";
const ANSWER: &str = "deck-app: shown";
const WAIT: Duration = Duration::from_millis(1500);

/// What this start of the app found.
pub enum Claim {
    /// No copy was running: this one is it. Hand the listener to [`answer`].
    First(TcpListener),
    /// A copy was running and has been asked to show its window: this one ends.
    Other,
    /// The port is held by something that isn't this app: start as before.
    Unknown,
}

/// Look for a running copy on `port`, asking it to show its window if there is one.
pub fn claim(port: u16) -> Claim {
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    if let Ok(listener) = TcpListener::bind(at) {
        return Claim::First(listener);
    }
    if ask_to_open(at) {
        Claim::Other
    } else {
        Claim::Unknown
    }
}

fn ask_to_open(at: SocketAddr) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(&at, WAIT) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(WAIT));
    let _ = stream.set_write_timeout(Some(WAIT));
    if stream.write_all(format!("{ASK}\n").as_bytes()).is_err() {
        return false;
    }
    let mut line = String::new();
    let _ = BufReader::new(stream).take_line(&mut line);
    line.trim() == ANSWER
}

/// The running copy: answer each later copy, and call `open` for it (on this thread,
/// which runs until the app ends). Anything that doesn't ask in our words is ignored.
pub fn answer(listener: TcpListener, open: impl Fn() + Send + 'static) {
    std::thread::Builder::new()
        .name("one-copy".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(WAIT));
                let _ = stream.set_write_timeout(Some(WAIT));
                let Ok(reading) = stream.try_clone() else {
                    continue;
                };
                let mut line = String::new();
                let _ = BufReader::new(reading).take_line(&mut line);
                if line.trim() == ASK {
                    let mut stream = stream;
                    let _ = stream.write_all(format!("{ANSWER}\n").as_bytes());
                    open();
                }
            }
        })
        .ok();
}

/// One short line at most, so a stranger on the port can't make us read forever.
trait TakeLine {
    fn take_line(self, line: &mut String) -> std::io::Result<usize>;
}

impl<R: std::io::Read> TakeLine for BufReader<R> {
    fn take_line(self, line: &mut String) -> std::io::Result<usize> {
        std::io::Read::take(self, 64).read_line(line)
    }
}
