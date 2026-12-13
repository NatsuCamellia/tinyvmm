//! Helpers shared by the integration tests.

use std::fs::OpenOptions;

/// Returns `true` if `/dev/kvm` can be opened for reading and writing.
///
/// Integration tests call this first and return early (skip) when it is
/// `false`, printing why, instead of failing on machines without KVM.
pub fn kvm_available() -> bool {
    match OpenOptions::new().read(true).write(true).open("/dev/kvm") {
        Ok(_) => true,
        Err(e) => {
            eprintln!("skipping: cannot open /dev/kvm: {e}");
            false
        }
    }
}
