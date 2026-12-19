// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_blueman::is_valid_address;

#[test]
fn bluetooth_mac_validation_accepts_valid_and_rejects_bad() {
    // Arrange & Act & Assert
    assert!(is_valid_address("AA:BB:CC:DD:EE:FF"));
    assert!(!is_valid_address("ZZ:BB:CC:DD:EE:FF"));
    assert!(!is_valid_address("short"));
}
