//! `greenlight dump --psi-members FILE` (`--api 1` for detekt 1.23.8's compiler). **Frozen
//! interface (E0); owner: P-psi.**
//!
//! Prints the `members-v1` format of `tools/rulesrc/MembersDump.kt`, byte for byte, so that
//! `tests/rulesrc_psi.rs` compares it with `tests/rulesrc/members/*.members` (written by
//! `tools/rulesrc/members-dump.sh --corpus` from `tests/parser/*.kt` with detekt 2.0.0-alpha.7):
//!
//! ```text
//! # members-v1 file=NAME utf16_len=N nodes=N errors=false
//! #ID Class start..end parent=#P children=[#C,...] hash=FNV64 text="first 80 chars..."
//!   member=value          (sorted by member; only rows with `PsiMember::dump`)
//! ```
//!
//! Only `KtElement`s are numbered (pre-order); offsets are UTF-16. A member whose row is not
//! registered is simply absent from greenlight's output: the test compares the lines greenlight
//! prints with the golden's lines of the same member, and counts the rest as not yet covered.

use crate::kotlin::KtFile;
use crate::rulesrc::spec::ApiGen;

/// The dump of one file. E0: refused ("not in this release"), the CLI exits 2 with it.
pub fn psi_members(_f: &KtFile, _gen: ApiGen) -> Result<String, String> {
    Err(format!("dump --psi-members: the PSI view is not in this release ({})", crate::rulesrc::NOT_IN_THIS_RELEASE))
}

/// FNV-1a 64 of the element's text as UTF-8, as `MembersDump.kt` hashes it.
pub fn text_hash(text: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in text {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_of_empty_text_is_the_fnv_basis() {
        // `#1 KtPackageDirective 0..0 ... hash=cbf29ce484222325 text=""` in every golden.
        assert_eq!(format!("{:016x}", text_hash(b"")), "cbf29ce484222325");
    }
}
