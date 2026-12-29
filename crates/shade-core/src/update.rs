use minisign_verify::{PublicKey, Signature};
use thiserror::Error;

pub const KEY: &str = "RWT5Mny28NxmxCbsM6rg0rI7uZU4xsez9QaBrlON2hJhVtfs3kDJLBND";
const HOME: &str = "https://github.com/D-Goth/Black-Lab-SHADE/releases";

// [MAJ-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub [u32; 3]);

impl Version {
    pub fn read(t: &str) -> Option<Self> {
        let mut p = t.trim().trim_start_matches('v').splitn(3, '.').map(|n| n.parse().ok());
        Some(Self([p.next()??, p.next()??, p.next()??]))
    }

    pub fn own() -> Self {
        Self::read(env!("CARGO_PKG_VERSION")).unwrap_or(Self([0; 3]))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0[0], self.0[1], self.0[2])
    }
}

// [MAJ-02]
#[derive(Debug, Error, PartialEq)]
pub enum UpdateError {
    #[error("La signature de la mise à jour est illisible.")]
    Unreadable,
    #[error("La signature de la mise à jour n’est pas celle de SHADE. Rien n’a été installé.")]
    Forged,
    #[error("La mise à jour annoncée n’est pas plus récente. Rien n’a été installé.")]
    Old,
}

pub fn news() -> String {
    format!("{HOME}/latest/download/shade.exe.minisig")
}

pub fn file(v: Version, name: &str) -> String {
    format!("{HOME}/download/v{v}/{name}")
}

// [MAJ-03]
pub fn claimed(sig: &str) -> Option<Version> {
    let l = sig.lines().find_map(|l| l.strip_prefix("trusted comment: "))?;
    l.split_whitespace().find_map(|w| w.strip_prefix("version:")).and_then(Version::read)
}

// [MAJ-04]
pub fn check(exe: &[u8], sig: &str, key: &str, now: Version) -> Result<Version, UpdateError> {
    let key = PublicKey::from_base64(key).map_err(|_| UpdateError::Unreadable)?;
    let s = Signature::decode(sig).map_err(|_| UpdateError::Unreadable)?;
    key.verify(exe, &s, false).map_err(|_| UpdateError::Forged)?;
    let v = claimed(sig).ok_or(UpdateError::Unreadable)?;
    if !exe.starts_with(b"MZ") {
        return Err(UpdateError::Forged);
    }
    if v <= now { Err(UpdateError::Old) } else { Ok(v) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &[u8] = "MZ contenu de SHADE".as_bytes();
    const TEST: &str = "RWTVeSGIhRgUz8GVHvhlnaehdaeM4142BeVrb3PC1oO1mnnOEJjYfaO5";
    const SIG: &str = "untrusted comment: signature from minisign secret key\nRUTVeSGIhRgUz7sm3QKx1Novs+CgQOyR1OAC45boutNa1j6zpE9H9YvscYFRTcRMD9kFNSTHvnmxakYSycTrC7BplDeT+XiNJg8=\ntrusted comment: shade version:0.9.1\njZBkMMHIEKrBq3kaAeEOqcg4m+TARUNrFF6c6PZyY9ZP3bOPRay5Kwfuag8QaSJwMFaYoI4jiWl2ktUTie6EDw==\n";

    #[test]
    fn versions() {
        assert!(Version::read("v0.10.0") > Version::read("0.9.12"));
        assert_eq!([Version::read("1.2"), Version::read("a.b.c"), Version::read("1.2.3-rc")], [None; 3]);
        assert_eq!(file(Version([0, 2, 0]), "shade.exe"), "https://github.com/D-Goth/Black-Lab-SHADE/releases/download/v0.2.0/shade.exe");
    }

    #[test]
    fn signature_obligatoire() {
        let old = Version([0, 9, 0]);
        assert_eq!(check(EXE, SIG, TEST, old), Ok(Version([0, 9, 1])));
        assert_eq!(check(EXE, SIG, TEST, Version([0, 9, 1])), Err(UpdateError::Old));
        assert_eq!(check(b"MZ autre contenu", SIG, TEST, old), Err(UpdateError::Forged));
        assert_eq!(check(EXE, SIG, KEY, old), Err(UpdateError::Forged));
        assert_eq!(check(EXE, &SIG.replace("0.9.1", "9.9.9"), TEST, old), Err(UpdateError::Forged));
        assert_eq!(check(EXE, "", TEST, old), Err(UpdateError::Unreadable));
        assert!(PublicKey::from_base64(KEY).is_ok());
    }
}
