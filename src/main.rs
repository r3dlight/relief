use nih_plug::prelude::*;
use std::sync::atomic::Ordering;

fn main() {
    // `RELIEF_DEMO=1` plays a drum and a held note into the compressor, to work on the interface
    // without a host.
    if std::env::var("RELIEF_DEMO").is_ok_and(|value| !value.is_empty()) {
        relief::DEMO.store(true, Ordering::Relaxed);
    }
    nih_export_standalone::<relief::Relief>();
}
