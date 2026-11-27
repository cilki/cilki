use pgp::composed::{Deserializable, Message, SignedPublicKey};
use std::error::Error;
use std::path::Path;

pub fn sign() {}

/// The armored public key that artifacts are signed with.
const PUBLIC_KEY: &str = include_str!("../keys/root@fossable.org");

/// Check that the given artifact was signed by the private key.
pub fn verify<P>(path: P) -> Result<(), Box<dyn Error>>
where
    P: AsRef<Path>,
{
    let (public_key, _) = SignedPublicKey::from_string(PUBLIC_KEY)?;
    verify_with(&public_key, path.as_ref())
}

/// Check that the armored, signed message at `path` was signed by
/// `public_key`.
fn verify_with(public_key: &SignedPublicKey, path: &Path) -> Result<(), Box<dyn Error>> {
    let (mut msg, _) = Message::from_armor_file(path)?;
    // `gpg --sign` compresses by default, and the signature is inside
    if msg.is_compressed() {
        msg = msg.decompress()?;
    }
    msg.verify_read(public_key)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pgp::{
        composed::{ArmorOptions, KeyType, MessageBuilder, SecretKeyParamsBuilder},
        crypto::hash::HashAlgorithm,
        types::{CompressionAlgorithm, Password},
    };

    #[test]
    fn embedded_public_key_parses() {
        SignedPublicKey::from_string(PUBLIC_KEY).unwrap();
    }

    /// Generate a throwaway key, sign `contents` with it, and write the
    /// armored message to a file, returning the key and the file path.
    fn signed_artifact(
        name: &str,
        compression: Option<CompressionAlgorithm>,
    ) -> (SignedPublicKey, std::path::PathBuf) {
        let mut rng = rand::thread_rng();
        let secret_key = SecretKeyParamsBuilder::default()
            .key_type(KeyType::Ed25519)
            .can_certify(true)
            .can_sign(true)
            .primary_user_id("test <test@example.com>".into())
            .build()
            .unwrap()
            .generate(&mut rng)
            .unwrap();

        let mut builder = MessageBuilder::from_bytes("", &b"artifact contents"[..]);
        if let Some(compression) = compression {
            builder.compression(compression);
        }
        builder.sign(&*secret_key, Password::empty(), HashAlgorithm::Sha256);
        let armored = builder
            .to_armored_string(&mut rng, ArmorOptions::default())
            .unwrap();

        let path = std::env::temp_dir().join(format!(
            "cilki-signing-{}-{name}.asc",
            std::process::id()
        ));
        std::fs::write(&path, armored).unwrap();
        (secret_key.to_public_key(), path)
    }

    #[test]
    fn verify_accepts_message_signed_by_the_key() {
        let (public_key, path) = signed_artifact("plain", None);
        let result = verify_with(&public_key, &path);
        std::fs::remove_file(&path).unwrap();
        result.unwrap();
    }

    #[test]
    fn verify_accepts_compressed_message() {
        let (public_key, path) = signed_artifact("zlib", Some(CompressionAlgorithm::ZLIB));
        let result = verify_with(&public_key, &path);
        std::fs::remove_file(&path).unwrap();
        result.unwrap();
    }

    #[test]
    fn verify_rejects_message_signed_by_another_key() {
        let (_, path) = signed_artifact("other", None);
        let result = verify(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err());
    }
}
