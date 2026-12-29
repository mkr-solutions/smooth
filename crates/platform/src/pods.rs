//! Listening to what AirPods broadcast about themselves. Nothing is sent to them and nothing is paired: it is the
//! same that every phone near them hears. Only while somebody asks for it, since a radio that listens costs power.
use crate::Post;
use smooth_core::pods::{believe, read, Pods, APPLE};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use windows::core::*;
use windows::Devices::Bluetooth::Advertisement::*;
use windows::Foundation::TypedEventHandler;
use windows::Storage::Streams::{DataReader, DataWriter};

/// The one that is believed: what it said, how strong it was, and when.
type Held = Option<(Pods, i16, Instant)>;

fn bytes(d: &BluetoothLEManufacturerData) -> Result<Vec<u8>> {
    let b = d.Data()?;
    let mut v = vec![0; b.Length()? as usize];
    DataReader::FromBuffer(&b)?.ReadBytes(&mut v)?;
    Ok(v)
}

fn listen(post: &Post<Option<Pods>>) -> Result<BluetoothLEAdvertisementWatcher> {
    let w = BluetoothLEAdvertisementWatcher::new()?;
    // Hear, do not ask: asking would make every device near answer.
    w.SetScanningMode(BluetoothLEScanningMode::Passive)?;
    // Only what Apple's earphones say about themselves is handed over at all.
    let begin = DataWriter::new()?;
    begin.WriteBytes(&[0x07, 0x19])?;
    w.AdvertisementFilter()?.Advertisement()?.ManufacturerData()?.Append(&BluetoothLEManufacturerData::Create(APPLE, &begin.DetachBuffer()?)?)?;
    let (post, held) = (post.clone(), Arc::new(Mutex::new(Held::None)));
    w.Received(&TypedEventHandler::new(move |_, args: Ref<BluetoothLEAdvertisementReceivedEventArgs>| {
        let Some(a) = args.as_ref() else { return Ok(()) };
        let signal = a.RawSignalStrengthInDBm()?;
        let said = a.Advertisement()?.ManufacturerData()?.into_iter().filter(|d| d.CompanyId().is_ok_and(|c| c == APPLE)).find_map(|d| read(&bytes(&d).ok()?));
        let (Some(p), Ok(mut held)) = (said, held.lock()) else { return Ok(()) };
        if believe(signal, held.map(|(_, strength, at)| (strength, at.elapsed().as_secs()))) {
            let new = held.is_none_or(|h| h.0 != p);
            *held = Some((p, signal, Instant::now()));
            if new {
                post(Some(p));
            }
        }
        Ok(())
    }))?;
    w.Start()?;
    Ok(w)
}

/// Send `true` to listen and `false` to stop. What is heard is posted when it is news, and `None` once nobody listens.
pub fn start(post: Post<Option<Pods>>) -> Sender<bool> {
    let (tx, rx) = channel::<bool>();
    crate::util::thread("pods", move || {
        let mut ear: Option<BluetoothLEAdvertisementWatcher> = None;
        for on in rx {
            match (on, &ear) {
                (true, None) => ear = listen(&post).ok(),
                (false, Some(w)) => {
                    let _ = w.Stop();
                    ear = None;
                    post(None);
                }
                _ => {}
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs a Bluetooth radio, so it is run by hand: `cargo test -p smooth-platform -- --ignored the_radio`.
    #[test]
    #[ignore]
    fn the_radio_lets_us_listen() {
        let heard = Arc::new(Mutex::new(None));
        let into = heard.clone();
        let post: Post<Option<Pods>> = Arc::new(move |p| *into.lock().unwrap() = p);
        let w = listen(&post).expect("the listener starts");
        std::thread::sleep(std::time::Duration::from_secs(4));
        assert_eq!(w.Status().unwrap(), BluetoothLEAdvertisementWatcherStatus::Started);
        w.Stop().unwrap();
        println!("heard: {:?}", *heard.lock().unwrap());
    }
}
