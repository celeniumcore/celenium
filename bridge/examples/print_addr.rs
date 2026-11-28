//! Prints a mainnet address plus its secret key so the /api/send guard can be
//! exercised against a live bridge without touching a funded wallet.

fn main() {
    // All-zero bytes are not a valid secp256k1 scalar; this one is, and the
    // address it derives holds no funds on any network.
    let secret = [1u8; 32];
    let pair = secp256k1::Keypair::from_seckey_slice(secp256k1::SECP256K1, &secret).unwrap();
    let params = celenium_consensus_core::config::params::MAINNET_PARAMS;
    let address = celenium_addresses::Address::new(
        params.prefix(),
        celenium_addresses::Version::PubKey,
        &pair.x_only_public_key().0.serialize(),
    );
    println!("address={address}");
    println!("secret={}", hex::encode(secret));
}
