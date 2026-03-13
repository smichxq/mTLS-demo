use reqwest::{Client, Certificate, Identity};
use std::fs;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    // CA证书
    let ca_cert = fs::read("ca/ca.crt")?;
    let ca = Certificate::from_pem(&ca_cert)?;

    // 客户端证书+key (PEM)
    let client_cert = fs::read("ca/clientA.pem")?;
    let identity = Identity::from_pem(&client_cert)?;

    let client = Client::builder()
        .add_root_certificate(ca)
        .identity(identity)
        .use_rustls_tls()
        .build()?;

    let resp = client
        .get("https://localhost/api")
        .send()
        .await?;

    println!("{}", resp.text().await?);

    Ok(())
}