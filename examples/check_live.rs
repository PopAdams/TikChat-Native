//! Anonymous read-only smoke test. Never log nicknames or comments.
use std::{collections::BTreeMap, time::Duration};
use tiktok_live_connector_rust::{ConnectionOptions, Event, TikTokLiveConnection};
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let name = std::env::args().nth(1).ok_or("Masukkan username TikTok")?;
    let mut client = TikTokLiveConnection::new(
        name,
        ConnectionOptions {
            connect_timeout: Duration::from_secs(25),
            ..Default::default()
        },
    )?;
    let mut events = client.subscribe();
    if let Err(e) = client.connect(None).await {
        eprintln!("Koneksi gagal: {e}");
        std::process::exit(1)
    }
    println!("LIVE tersambung");
    let mut counts = BTreeMap::new();
    let _ = tokio::time::timeout(Duration::from_secs(15), async {
        while let Ok(e) = events.recv().await {
            if matches!(e, Event::Disconnected { .. }) {
                break;
            }
            *counts.entry(e.name().to_string()).or_insert(0usize) += 1;
        }
    })
    .await;
    println!("{counts:?}");
    client.disconnect().await?;
    Ok(())
}
