// Copyright (c) 2027 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

//! Deliberately narrow OpenPGP verifier for the upstream Windows checksum list.
//! Accept a single v4 binary signature packet (RSA-4096 / SHA-512) only.
use super::{file_guard, invalid};
use sha2::{Digest, Sha512};
use std::io::{self, Read};
use std::path::Path;
use windows_sys::Win32::Security::Cryptography::*;

const KEY: &[u8; 539] = include_bytes!("../licences/yt-dlp-public.blob");
pub(super) const PROOF: &str = "yt-dlp.signed";
const MAX: u64 = 128 * 1024;

fn rsa_verify(bytes: &[u8], signature: &[u8]) -> io::Result<()> {
    let mut provider = std::ptr::null_mut();
    let mut key = std::ptr::null_mut();
    let padding = BCRYPT_PKCS1_PADDING_INFO {
        pszAlgId: BCRYPT_SHA512_ALGORITHM,
    };
    // SAFETY: all input buffers and padding stay alive during the synchronous
    // calls. Handles are released only after a successful creation.
    unsafe {
        if BCryptOpenAlgorithmProvider(&mut provider, BCRYPT_RSA_ALGORITHM, std::ptr::null_mut(), 0)
            != 0
        {
            return Err(invalid());
        }
        let imported = BCryptImportKeyPair(
            provider,
            std::ptr::null_mut(),
            BCRYPT_RSAPUBLIC_BLOB,
            &mut key,
            KEY.as_ptr(),
            KEY.len() as u32,
            0,
        );
        let mut valid = false;
        if imported == 0 {
            valid = BCryptVerifySignature(
                key,
                (&padding as *const BCRYPT_PKCS1_PADDING_INFO).cast(),
                bytes.as_ptr(),
                bytes.len() as u32,
                signature.as_ptr(),
                signature.len() as u32,
                BCRYPT_PAD_PKCS1,
            ) == 0;
            BCryptDestroyKey(key);
        }
        BCryptCloseAlgorithmProvider(provider, 0);
        if !valid {
            return Err(invalid());
        }
    }
    Ok(())
}

pub(super) fn read(dir: &Path, name: &str) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    file_guard(&dir.join(name))?
        .take(MAX + 1)
        .read_to_end(&mut data)?;
    if data.is_empty() || data.len() as u64 > MAX {
        return Err(invalid());
    }
    Ok(data)
}

pub(super) fn decode(record: &[u8]) -> io::Result<(u32, String)> {
    if record.len() < 560 || record[0] != 0x89 {
        return Err(invalid());
    }
    let length = u16::from_be_bytes([record[1], record[2]]) as usize;
    let packet = record.get(3..3 + length).ok_or_else(invalid)?;
    let data = &record[3 + length..];
    if packet.len() < 52
        || packet[..6] != [4, 0, 1, 10, 0, 29]
        || packet[6..9] != [22, 33, 4]
        || packet[29..31] != [5, 2]
        || packet[35..39] != [0, 10, 9, 16]
    {
        return Err(invalid());
    }
    let stamp = u32::from_be_bytes(packet[31..35].try_into().unwrap());
    let mut hash = Sha512::new();
    hash.update(data);
    hash.update(&packet[..35]);
    hash.update([4, 255, 0, 0, 0, 35]);
    let digest = hash.finalize();
    if digest[..2] != packet[47..49] {
        return Err(invalid());
    }
    if stamp < 1795477760 {
        return Err(invalid());
    }
    let bits = u16::from_be_bytes([packet[49], packet[50]]) as usize;
    let raw = &packet[51..];
    if bits == 0
        || bits > 4096
        || raw.len() != bits.div_ceil(8)
        || raw.len() * 8 - raw[0].leading_zeros() as usize != bits
    {
        return Err(invalid());
    }
    let mut padded = [0; 512];
    padded[512 - raw.len()..].copy_from_slice(raw);
    rsa_verify(&digest, &padded)?;
    let mut lines = std::str::from_utf8(data)
        .map_err(|_| invalid())?
        .lines()
        .filter_map(|line| {
            let (sha, name) = line.split_once("  ")?;
            if name != "yt-dlp.exe"
                || sha.len() != 64
                || !sha.bytes().all(|c| c.is_ascii_hexdigit())
            {
                return None;
            }
            Some(sha.to_ascii_lowercase())
        });
    let sha = lines.next().ok_or_else(invalid)?;
    if lines.next().is_some() {
        return Err(invalid());
    }
    Ok((stamp, sha))
}
