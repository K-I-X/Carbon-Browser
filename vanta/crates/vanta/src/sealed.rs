//! A secret as only Windows can read it again, for this person on this computer (DPAPI). The sealed text may lie in a file.
use anyhow::{Context, Result};
use windows::Win32::{
    Foundation::{HLOCAL, LocalFree},
    Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData},
};
use windows::core::PCWSTR;

fn taken(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    unsafe {
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        _ = LocalFree(Some(HLOCAL(out.pbData.cast())));
        bytes
    }
}

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr().cast_mut() }
}

pub fn seal(text: &str) -> Result<String> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe { CryptProtectData(&blob(text.as_bytes()), PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }
        .context("Windows couldn't protect the key, so it wasn't kept")?;
    Ok(taken(out).iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn open(sealed: &str) -> Result<String> {
    let bytes: Vec<u8> = (0..sealed.len() / 2)
        .map(|at| sealed.get(at * 2..at * 2 + 2).and_then(|two| u8::from_str_radix(two, 16).ok()))
        .collect::<Option<_>>()
        .context("It is damaged")?;
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe { CryptUnprotectData(&blob(&bytes), None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }.context("Windows can't open it")?;
    Ok(String::from_utf8(taken(out))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_comes_back_and_cant_be_read_before() {
        let sealed = seal("BSA-kéy").unwrap();
        assert!(!sealed.contains("BSA") && sealed.len() > 100);
        assert_eq!(open(&sealed).unwrap(), "BSA-kéy");
        assert!(open("").is_err() && open("é").is_err() && open(&sealed.replace(&sealed[200..210], "0123456789")).is_err());
    }
}
