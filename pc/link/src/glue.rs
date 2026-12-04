//! The hub over the link: each signed-in phone's messages go to the hub, and the hub's
//! answers and news go back to the right phones. The PC app runs this; so do the
//! end-to-end tests.

use std::sync::Arc;

use deck_core::hub::{Hub, Outgoing};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::server::{Link, LinkEvent};

/// Run until the link ends. Pairing and sign-in news (everything that isn't a phone's
/// message) is passed on to `others`, for the PC's window to show.
pub async fn run(
    link: Arc<Link>,
    mut events: UnboundedReceiver<LinkEvent>,
    hub: Hub,
    mut out: UnboundedReceiver<Outgoing>,
    others: UnboundedSender<LinkEvent>,
) {
    loop {
        tokio::select! {
            event = events.recv() => {
                let Some(event) = event else { break };
                match &event {
                    LinkEvent::Message { phone, message } => {
                        // Each message on its own, so a key running its steps never holds up Panic
                        let (hub, phone, message) = (hub.clone(), phone.clone(), message.clone());
                        tokio::spawn(async move { hub.handle(&phone, &message).await });
                        continue;
                    }
                    LinkEvent::Connected { phone, .. } => hub.welcome(phone),
                    _ => {}
                }
                let _ = others.send(event);
            }
            message = out.recv() => {
                match message {
                    Some(Outgoing::To(phone, message)) => link.send(&phone, &message),
                    Some(Outgoing::All(message)) => link.broadcast(&message),
                    Some(Outgoing::Settings(_) | Outgoing::Recap(_)) => {} // for the app, not for phones
                    None => break,
                }
            }
        }
    }
}
