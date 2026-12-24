//! Phones: pairing, naming, forgetting, their batteries and what they save.

use super::*;

impl Engine {
    /// A phone changed the settings (switched decks, turned Mic Guard on): save them.
    pub(super) fn saved_by_phone(&self, settings: Settings) {
        let meters = settings.mic_guard.on;
        if let Err(problem) = self.write(&settings) {
            self.toast(false, problem);
        }
        self.change_view(|view| view.settings = Arc::new(settings));
        if meters {
            self.listen_to_meters();
        }
    }

    pub(super) fn refresh_phones(&self) {
        let connected = self.inner.link.connected();
        let phones: Vec<PhoneView> = self
            .inner
            .link
            .paired()
            .into_iter()
            .map(|phone| PhoneView {
                health: if connected.contains(&phone.id) {
                    lock(&self.inner.health).get(&phone.id).cloned()
                } else {
                    None
                },
                connected: connected.contains(&phone.id),
                id: phone.id,
                name: phone.name,
                paired: phone.paired,
                seen: phone.seen,
            })
            .collect();
        self.change_view(|view| view.phones = phones);
    }

    /// Show a QR code to pair a phone: its link, with a fresh one-time ticket.
    pub fn show_pairing(&self) -> String {
        let link = self.new_ticket();
        self.change_view(|view| view.pairing = Some(link.clone()));
        self.check_network();
        link
    }

    /// Is Windows hiding this PC from phones? Asked aside: it takes Windows a moment.
    pub(super) fn check_network(&self) {
        let engine = self.clone();
        self.inner.runtime.spawn(async move {
            let laptop = engine.inner.laptop.clone();
            let public = tokio::task::spawn_blocking(move || laptop.network_is_public())
                .await
                .ok()
                .flatten()
                .unwrap_or(false);
            if engine.inner.view.borrow().link.public_network != public {
                engine.change_view(|view| view.link.public_network = public);
            }
        });
    }

    /// The QR code is put away: its ticket stops being renewed (and runs out by itself).
    pub fn hide_pairing(&self) {
        lock(&self.inner.pairing).take();
        self.change_view(|view| {
            view.pairing = None;
            view.browser_pairing = None;
            view.just_paired.clear();
        });
    }

    pub(super) fn new_ticket(&self) -> String {
        let ticket = self.inner.link.new_ticket();
        let addresses = network::home_addresses();
        let link = self.inner.link.pair_link(&ticket, &addresses);
        // The same ticket opens the deck in a web browser (plan 9.19), at the likeliest address
        let browser = addresses
            .first()
            .map(|address| self.inner.link.web_link(&ticket, address));
        *lock(&self.inner.pairing) = Some((ticket, Instant::now()));
        self.change_view(|view| {
            view.link.addresses = addresses;
            view.browser_pairing = browser;
        });
        link
    }

    /// Add a phone › Use a web browser › Copy address (plan 9.19): the address with its
    /// one-time ticket, to paste on the tablet or computer that will show the deck.
    pub fn copy_browser_link(&self) {
        let Some(address) = self.snapshot().browser_pairing else {
            self.toast(
                false,
                "This PC isn't on a home network, so a browser can't reach it.",
            );
            return;
        };
        match self.inner.laptop.copy_text(&address) {
            Ok(()) => self.toast(
                true,
                "Address copied. Open it in the other device's browser within 5 minutes.",
            ),
            Err(problem) => self.toast(false, problem),
        }
    }

    /// The person's answer to "pair this phone?" (matching numbers).
    pub fn answer_pairing(&self, yes: bool) -> bool {
        let answered = self.inner.link.answer_pairing(yes);
        self.change_view(|view| view.asking = None);
        answered
    }

    /// Unpair a phone: it is let go at once and can't sign in again.
    pub fn forget_phone(&self, phone: &str) -> bool {
        let gone = self.inner.link.forget(phone);
        self.drop_jobs(|id| id == phone);
        self.refresh_phones();
        gone
    }

    /// A removed phone's job goes with it.
    pub(super) fn drop_jobs(&self, gone: impl Fn(&str) -> bool) {
        let mut settings = self.inner.hub.settings();
        let before = settings.phone_jobs.len();
        settings.phone_jobs.retain(|id, _| !gone(id));
        if settings.phone_jobs.len() != before {
            if let Err(problem) = self.save_settings(settings) {
                self.tell(false, problem);
            }
        }
    }

    /// Unpair every phone. Each must pair again.
    pub fn forget_all_phones(&self) -> usize {
        let ids: Vec<String> = self.inner.link.paired().into_iter().map(|p| p.id).collect();
        let gone = ids.iter().filter(|id| self.inner.link.forget(id)).count();
        self.drop_jobs(|_| true);
        self.refresh_phones();
        gone
    }

    pub fn rename_phone(&self, phone: &str, name: &str) -> Result<String, String> {
        let named = self
            .inner
            .link
            .rename(phone, name)
            .map_err(str::to_string)?;
        let you = serde_json::json!({"type": "you", "name": named});
        self.inner.link.send(phone, &you);
        self.refresh_phones();
        Ok(named)
    }

    /// Identify: the phone fills its screen with its name and buzzes for 3 s, so you know
    /// which one it is. Only a connected phone can.
    pub fn identify_phone(&self, phone: &str) -> Result<(), String> {
        let view = self.snapshot();
        let found = view.phones.iter().find(|p| p.id == phone);
        match found {
            Some(p) if p.connected => {
                let message = serde_json::json!({"type": "identify", "name": p.name});
                self.inner.link.send(phone, &message);
                Ok(())
            }
            Some(p) => Err(format!("{} isn't connected", p.name)),
            None => Err("That phone isn't paired any more".into()),
        }
    }

    /// Tell a phone to use these effects (Auto, Full or Light), as if picked in its Look.
    pub fn set_phone_effects(&self, phone: &str, effects: &str) -> Result<(), String> {
        if !PHONE_EFFECTS.contains(&effects) {
            return Err("That isn't an effects choice".into());
        }
        if !self.inner.link.connected().iter().any(|id| id == phone) {
            return Err("Connect the phone first".into());
        }
        let message = serde_json::json!({"type": "effects", "effects": effects});
        self.inner.link.send(phone, &message);
        Ok(())
    }

    /// Every few seconds, ask each connected phone to answer at once: how fast it does is
    /// "Answers in 28 ms right now".
    pub(super) async fn ping_phones(self) {
        let mut stop = self.inner.stop.subscribe();
        loop {
            tokio::select! {
                _ = tokio::time::sleep(PING_EVERY) => {}
                _ = stop.changed() => return,
            }
            for phone in self.inner.link.connected() {
                let t = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
                lock(&self.inner.pings).insert(phone.clone(), (t, Instant::now()));
                self.inner
                    .link
                    .send(&phone, &serde_json::json!({"type": "ping", "t": t}));
            }
        }
    }

    /// A phone renaming or unpairing itself from its own Look page (module 49). Every
    /// other message from a phone goes to the hub instead.
    pub(super) fn about_the_phone(&self, phone: &str, message: &serde_json::Value) {
        // The phone timed its last tap, touch to OBS's answer, and sent it along
        if let Some(ms) = message["tapMs"].as_u64() {
            self.in_report(|report| report.tap(ms.min(u32::MAX as u64) as u32));
        }
        self.count_dismissal(message);
        let id = message
            .get("id")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let answer = |ok: bool, toast: String, name: Option<&str>| {
            let mut ack = serde_json::json!({"type": "ack", "id": id, "ok": ok, "toast": toast});
            if let Some(name) = name {
                ack["name"] = serde_json::json!(name);
            }
            self.inner.link.send(phone, &ack);
        };
        let was = self
            .inner
            .link
            .paired()
            .into_iter()
            .find(|known| known.id == phone)
            .map(|known| known.name);
        match message["type"].as_str() {
            Some("rename_me") => {
                let asked = message["name"].as_str().unwrap_or_default();
                match self.rename_phone(phone, asked) {
                    Ok(name) => {
                        answer(
                            true,
                            format!("This phone is now called {name}"),
                            Some(&name),
                        );
                        if let Some(was) = was {
                            self.log(format!("{was} is now called {name}"), "", "neutral");
                        }
                    }
                    Err(problem) => answer(false, problem, None),
                }
            }
            Some("health") => {
                {
                    let mut all = lock(&self.inner.health);
                    let before = all.get(phone).cloned().unwrap_or_default();
                    all.insert(phone.to_string(), read_health(message, &before));
                }
                self.refresh_phones();
            }
            Some("pong") => {
                let asked = lock(&self.inner.pings).remove(phone);
                if let Some((t, at)) = asked {
                    if message["t"].as_u64() == Some(t) {
                        let ms = at.elapsed().as_millis() as u64;
                        lock(&self.inner.health)
                            .entry(phone.to_string())
                            .or_default()
                            .answers_ms = Some(ms);
                        self.refresh_phones();
                    }
                }
            }
            Some("forget_me") => {
                answer(true, "Unpaired".into(), None);
                if self.forget_phone(phone) {
                    let name = was.unwrap_or_else(|| "A phone".into());
                    self.log(format!("{name} unpaired itself"), "", "neutral");
                }
            }
            _ => {}
        }
    }

    pub(super) async fn follow_link(self, mut news: mpsc::UnboundedReceiver<LinkEvent>) {
        while let Some(event) = news.recv().await {
            match event {
                LinkEvent::Connected { name, phone } => {
                    if !lock(&self.inner.seen_phones).insert(phone.clone()) {
                        self.in_report(|report| report.reconnects += 1);
                    }
                    // The phone shows its own name as this PC keeps it (Look › This phone)
                    let you = serde_json::json!({"type": "you", "name": name});
                    self.inner.link.send(&phone, &you);
                    self.refresh_phones();
                    self.log(format!("{name} connected"), "", "ok");
                }
                LinkEvent::Disconnected { phone } => {
                    lock(&self.inner.health).remove(&phone);
                    lock(&self.inner.pings).remove(&phone);
                    let name = self
                        .inner
                        .view
                        .borrow()
                        .phones
                        .iter()
                        .find(|known| known.id == phone)
                        .map(|known| known.name.clone());
                    self.refresh_phones();
                    if let Some(name) = name {
                        self.log(format!("{name} left"), "", "neutral");
                    }
                }
                LinkEvent::PairingAsked { name, code } => {
                    self.change_view(|view| view.asking = Some(Asking { name, code }))
                }
                LinkEvent::PairingEnded => self.change_view(|view| view.asking = None),
                LinkEvent::Paired { name, .. } => {
                    self.refresh_phones();
                    self.toast(true, format!("Paired with {name}"));
                    self.log(format!("Paired: {name}"), "", "ok");
                    // The ticket on the screen was just used: the next phone gets a new one
                    if lock(&self.inner.pairing).is_some() {
                        self.show_pairing();
                        self.change_view(|view| view.just_paired = name);
                    }
                }
                LinkEvent::Message { phone, message } => self.about_the_phone(&phone, &message),
            }
        }
    }

    /// The state the phones get now, as they read it.
    pub fn phone_state(&self) -> Value {
        self.inner.hub.state_message()
    }

    pub(super) async fn keep_ticket_fresh(self) {
        let mut stop = self.inner.stop.subscribe();
        loop {
            let shown = lock(&self.inner.pairing).is_some();
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(if shown { 5 } else { 15 })) => {}
                _ = stop.changed() => return,
            }
            let stale = lock(&self.inner.pairing)
                .as_ref()
                .is_some_and(|(_, made)| made.elapsed() >= TICKET_REFRESH);
            if stale {
                self.show_pairing();
            } else if shown {
                // Made private while the code shows: the warning goes by itself
                self.check_network();
            }
        }
    }
}
