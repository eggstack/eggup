//! Staging-only loopback acquisition probe; no network outside localhost.
use eggup_acquisition::{AcquisitionRequest, AcquisitionTransport, CancelFlag, FetchLimits};
use eggup_eggfetch::{EggfetchConfig, EggfetchTransport};
use std::{path::PathBuf, time::Duration};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let request = AcquisitionRequest::new(&args[1]).expect("fixture URL");
    let destination = PathBuf::from(&args[2]);
    let should_succeed = args[3] == "success";
    let limits = FetchLimits::new(64, 64, Duration::from_secs(3), Duration::from_secs(5))
        .expect("bounded fixture limits");
    let adapter = EggfetchTransport::strict(EggfetchConfig::strict()).expect("adapter");
    let cancel = CancelFlag::new();
    let result = adapter.fetch_metadata(&request, limits, &cancel);
    if should_succeed {
        assert_eq!(result.unwrap().success().unwrap().bytes(), b"ok");
        let evidence = adapter.fetch_artifact(&request, &destination, limits, &cancel)
            .unwrap().success().unwrap();
        assert_eq!(evidence.bytes_written(), 2);
        assert_eq!(std::fs::read(&destination).unwrap(), b"ok");
        assert!(adapter.fetch_artifact(&request, &destination, limits, &cancel).is_err());
        assert_eq!(std::fs::read(&destination).unwrap(), b"ok");
    } else {
        assert!(result.is_err(), "invalid TLS peer returned metadata");
        assert!(adapter.fetch_artifact(&request, &destination, limits, &cancel).is_err());
        assert!(!destination.exists());
    }
}
