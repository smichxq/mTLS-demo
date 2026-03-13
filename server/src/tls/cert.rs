use axum_server::tls_rustls::RustlsConfig;
use rustls::{RootCertStore, ServerConfig, pki_types::PrivateKeyDer, server::WebPkiClientVerifier};
use std::{fs::File, io::{self, BufReader}, sync::Arc};
use rustls::pki_types::CertificateDer;


fn load_key(path: &str) -> io::Result<PrivateKeyDer<'static>> {
    let keyfile = File::open(path)?;
    let mut reader = BufReader::new(keyfile);

    let mut keys = rustls_pemfile::pkcs8_private_keys(&mut reader)
        .collect::<Result<Vec<_>, _>>()?;

    if let Some(key) = keys.pop() {
        return Ok(rustls::pki_types::PrivateKeyDer::Pkcs8(key));
    }

    Err(io::Error::new(io::ErrorKind::InvalidInput, "No private key found"))
}

fn load_certs(path: &str) -> io::Result<Vec<CertificateDer<'static>>> {
    let certfile = File::open(path)?;
    let mut reader = BufReader::new(certfile);

    let certs = rustls_pemfile::certs(&mut reader)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(certs)
}

pub fn get_tls_config() -> RustlsConfig {
    
    let certs = load_certs("ca/server.crt");
    let key = load_key("ca/server.key");


    // 加载根证书
    let mut client_ca = RootCertStore::empty();
    client_ca.add_parsable_certificates(load_certs("ca/ca.crt").unwrap());


    let t = WebPkiClientVerifier::builder(Arc::new(client_ca)).build().unwrap();
    let rustls_config = ServerConfig::builder()
        .with_client_cert_verifier(
            t
        )
        .with_single_cert(certs.unwrap(), key.unwrap())
        .unwrap();

    let config = RustlsConfig::from_config(Arc::new(rustls_config));

    return config;
}