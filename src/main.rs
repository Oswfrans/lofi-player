use std::env;
use std::process;
use std::sync::mpsc;

use rodio::{Decoder, OutputStream, Sink};
use stream_download::storage::temp::TempStorageProvider;
use stream_download::StreamDownload;

const STATIONS: &[(&str, &str)] = &[
    ("Lofi Girl", "https://play.streamafrica.net/lofiradio"),
    ("Chillhop", "https://streams.fluxfm.de/Chillhop/mp3-128/streams.fluxfm.de/"),
    ("Box Lofi", "https://stream.zeno.fm/f3wvbbqmdg8uv"),
    ("Lofi Cafe", "https://stream.zeno.fm/0r0xa792kwzuv"),
];

fn print_stations() {
    println!("Available stations:");
    for (i, (name, url)) in STATIONS.iter().enumerate() {
        println!("  {}: {} ({})", i + 1, name, url);
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|a| a == "--list" || a == "-l") {
        print_stations();
        return Ok(());
    }

    let station_idx = if let Some(pos) = args.iter().position(|a| a == "--station" || a == "-s") {
        let n: usize = args
            .get(pos + 1)
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| {
                eprintln!("Error: --station requires a number (1-{})", STATIONS.len());
                process::exit(1);
            });
        if n == 0 || n > STATIONS.len() {
            eprintln!("Error: station number must be between 1 and {}", STATIONS.len());
            process::exit(1);
        }
        n - 1
    } else {
        0
    };

    let (name, url) = STATIONS[station_idx];
    println!("Station: {}", name);
    println!("URL:     {}", url);
    println!("Connecting...");

    let reader = StreamDownload::new_http(
        url.parse().unwrap(),
        TempStorageProvider::default(),
        stream_download::Settings::default(),
    )
    .await?;

    let (_stream, stream_handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&stream_handle)?;
    let source = Decoder::new(reader)?;
    sink.append(source);

    println!("Playing... Press Ctrl+C to stop.");

    let (tx, rx) = mpsc::channel();
    ctrlc::set_handler(move || {
        let _ = tx.send(());
    })?;

    rx.recv()?;
    println!("\nStopping playback. Goodbye!");
    sink.stop();

    Ok(())
}
