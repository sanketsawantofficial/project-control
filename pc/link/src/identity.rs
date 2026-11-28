//! The PC's own certificate: made on first start, kept in the app's folder, and named
//! by its SHA-256 fingerprint. The phone trusts this certificate for this PC and no
//! other ("pinning"), so nobody else on the Wi-Fi can pretend to be the PC.

use std::fs;
use std::io;
use std::path::Path;

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use sha2::{Digest, Sha256};

use crate::pairing::b64;

const CERT_FILE: &str = "pc-certificate.pem";
const KEY_FILE: &str = "pc-key.pem";

/// The certificate and its key.
pub struct Identity {
    pub certificate: CertificateDer<'static>,
    pub key: PrivateKeyDer<'static>,
}

impl Identity {
    /// The PC's identity from `folder`, made there on first use.
    pub fn load_or_make(folder: &Path) -> io::Result<Identity> {
        let (cert_path, key_path) = (folder.join(CERT_FILE), folder.join(KEY_FILE));
        if cert_path.exists() && key_path.exists() {
            let certificate = CertificateDer::from_pem_file(&cert_path).map_err(invalid)?;
            let key = PrivateKeyDer::from_pem_file(&key_path).map_err(invalid)?;
            return Ok(Identity { certificate, key });
        }
        let made = Identity::make()?;
        fs::create_dir_all(folder)?;
        let (cert_pem, key_pem) = made.pem;
        // The key first: a certificate without its key would be useless next time
        deck_core::store::write_whole_file(&key_path, key_pem.as_bytes())?;
        deck_core::store::write_whole_file(&cert_path, cert_pem.as_bytes())?;
        Ok(made.identity)
    }

    /// A new P-256 certificate (Android 6 knows P-256). Only the fingerprint matters, so
    /// the name in it is a plain placeholder.
    fn make() -> io::Result<Made> {
        let made =
            rcgen::generate_simple_self_signed(vec!["deck.local".to_string()]).map_err(invalid)?;
        let pem = (made.cert.pem(), made.signing_key.serialize_pem());
        let certificate = made.cert.der().clone();
        let key = PrivateKeyDer::try_from(made.signing_key.serialize_der()).map_err(invalid)?;
        Ok(Made {
            identity: Identity { certificate, key },
            pem,
        })
    }

    /// A fresh identity kept only in memory, for tests and the stand-in.
    pub fn in_memory() -> io::Result<Identity> {
        Ok(Identity::make()?.identity)
    }

    /// SHA-256 of the certificate, as base64url: what the QR code and the phone carry.
    pub fn fingerprint(&self) -> String {
        fingerprint_of(&self.certificate)
    }

    pub fn fingerprint_bytes(&self) -> Vec<u8> {
        Sha256::digest(self.certificate.as_ref()).to_vec()
    }
}

struct Made {
    identity: Identity,
    pem: (String, String),
}

/// SHA-256 of a certificate, as base64url.
pub fn fingerprint_of(certificate: &CertificateDer<'_>) -> String {
    b64(&Sha256::digest(certificate.as_ref()))
}

fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}
