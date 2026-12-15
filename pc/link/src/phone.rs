//! A stand-in phone: the link from the phone's side, as the Kotlin app does it. The
//! tests drive the PC with it, and it shows exactly what a phone must do:
//!
//! 1. Connect with TLS and accept only the PC certificate with the pinned fingerprint.
//! 2. Read the PC's `hello` and its challenge.
//! 3. Sign in with the proof, or pair (a QR ticket, or matching numbers).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, CryptoProvider};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use tokio_rustls::TlsConnector;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;

use crate::identity::fingerprint_of;
use crate::pairing::{commit, proof, random_text, unb64, NONCE_BYTES};
use crate::server::LINK_VERSION;

/// Trusts one certificate only: the one whose fingerprint the QR code carried.
#[derive(Debug)]
struct Pinned {
    fingerprint: String,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Pinned {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if crate::pairing::same(&fingerprint_of(end_entity), &self.fingerprint) {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("not this phone's PC".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// TLS to the PC at `address`, trusting only the certificate `fingerprint`.
async fn tls_to(
    address: SocketAddr,
    fingerprint: &str,
    tls12_only: bool,
) -> Result<TlsStream<TcpStream>, String> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let versions: &[&rustls::SupportedProtocolVersion] = if tls12_only {
        &[&rustls::version::TLS12]
    } else {
        &[&rustls::version::TLS13, &rustls::version::TLS12]
    };
    let config = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(versions)
        .map_err(|e| e.to_string())?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(Pinned {
            fingerprint: fingerprint.to_string(),
            provider,
        }))
        .with_no_client_auth();
    let tcp = TcpStream::connect(address)
        .await
        .map_err(|e| e.to_string())?;
    let name = ServerName::try_from("deck.local").map_err(|e| e.to_string())?;
    TlsConnector::from(Arc::new(config))
        .connect(name, tcp)
        .await
        .map_err(|e| e.to_string())
}

/// What a web browser gets for one plain request (plan 9.19), as `GET <path>`: the
/// whole answer, head and body, as text.
pub async fn fetch_page(
    address: SocketAddr,
    fingerprint: &str,
    path: &str,
) -> Result<String, String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut tls = tls_to(address, fingerprint, false).await?;
    let request = format!("GET {path} HTTP/1.1\r\nHost: deck.local\r\nAccept: text/html\r\n\r\n");
    tls.write_all(request.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let mut answer = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(5), tls.read_to_end(&mut answer)).await;
    Ok(String::from_utf8_lossy(&answer).into_owned())
}

/// One connection from a stand-in phone.
pub struct StandInPhone {
    socket: WebSocketStream<TlsStream<TcpStream>>,
    /// The PC's hello: its name and this connection's challenge.
    pub hello: Value,
    /// The fingerprint this phone trusts.
    pub fingerprint: String,
}

impl StandInPhone {
    /// Connect to the PC at `address`, trusting only the certificate `fingerprint`.
    /// TLS 1.2 only with `tls12_only`, as Android 6 speaks it.
    pub async fn connect(
        address: SocketAddr,
        fingerprint: &str,
        tls12_only: bool,
    ) -> Result<StandInPhone, String> {
        let tls = tls_to(address, fingerprint, tls12_only).await?;
        let (socket, _) = tokio_tungstenite::client_async("wss://deck.local/", tls)
            .await
            .map_err(|e| e.to_string())?;
        let mut phone = StandInPhone {
            socket,
            hello: Value::Null,
            fingerprint: fingerprint.to_string(),
        };
        phone.hello = phone.next().await.ok_or("the PC said no hello")?;
        Ok(phone)
    }

    /// This connection's challenge.
    pub fn challenge(&self) -> String {
        self.hello["challenge"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    pub async fn send(&mut self, message: &Value) {
        let _ = self.socket.send(Message::text(message.to_string())).await;
    }

    /// Send raw text, as a broken or hostile phone might.
    pub async fn send_text(&mut self, text: &str) {
        let _ = self.socket.send(Message::text(text.to_string())).await;
    }

    /// The next message from the PC, or `None` if it closed or said nothing for 5 s.
    pub async fn next(&mut self) -> Option<Value> {
        loop {
            let message = tokio::time::timeout(Duration::from_secs(5), self.socket.next())
                .await
                .ok()??;
            match message {
                Ok(Message::Text(text)) => return serde_json::from_str(text.as_str()).ok(),
                Ok(Message::Close(_)) | Err(_) => return None,
                Ok(_) => continue,
            }
        }
    }

    /// Sign in as a paired phone. Gives the PC's answer: welcome, or refused.
    pub async fn sign_in(&mut self, phone: &str, secret: &str) -> Option<Value> {
        let proof = proof(secret, &self.challenge(), &self.fingerprint).unwrap_or_default();
        let auth = json!({"type": "auth", "v": LINK_VERSION, "phone": phone, "proof": proof});
        self.send(&auth).await;
        self.next().await
    }

    /// Pair with a QR code's ticket. Gives the PC's answer: paired, or refused.
    pub async fn pair_with_ticket(&mut self, ticket: &str, name: &str) -> Option<Value> {
        let pair = json!({"type": "pair", "v": LINK_VERSION, "ticket": ticket, "name": name});
        self.send(&pair).await;
        self.next().await
    }

    /// Start pairing by matching numbers. Gives the six digits this phone shows, once
    /// the PC is asking its person; then read `paired` or `refused` with [`next`].
    ///
    /// [`next`]: StandInPhone::next
    pub async fn pair_with_numbers(&mut self, name: &str) -> Result<String, Value> {
        let nonce_text = random_text(NONCE_BYTES);
        let nonce = unb64(&nonce_text).unwrap_or_default();
        let start = json!({"type": "pair_start", "v": LINK_VERSION, "name": name, "commit": commit(&nonce)});
        self.send(&start).await;
        let answer = self.next().await.unwrap_or(Value::Null);
        if answer["type"] != "pair_nonce" {
            return Err(answer);
        }
        let pc_nonce = unb64(answer["nonce"].as_str().unwrap_or_default()).unwrap_or_default();
        self.send(&json!({"type": "pair_reveal", "nonce": nonce_text}))
            .await;
        let wait = self.next().await.unwrap_or(Value::Null);
        if wait["type"] != "pair_wait" {
            return Err(wait);
        }
        let fingerprint = unb64(&self.fingerprint).unwrap_or_default();
        Ok(crate::pairing::code(&fingerprint, &nonce, &pc_nonce))
    }
}
