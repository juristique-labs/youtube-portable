// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

//! Embedded trust root. No catalogue read from the application directory or network.
#[path = "signed.rs"]
mod signed;
use super::{Event, Outcome, Progress, Worker, component, run_process};
use crate::{language::tr, windows};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::{self, Read, Seek, Write};
use std::{
    fs::{self, File},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Pending,
    Absent,
    Rejected,
    Verified,
}

#[derive(Clone, Debug)]
pub enum Mode {
    Check,
    Online,
    Local(PathBuf),
    Upgrade(PathBuf),
}

#[derive(Deserialize)]
struct Catalog {
    schema: u8,
    version: String,
    components: [Tool; 4],
}

#[derive(Deserialize)]
pub struct Tool {
    pub file: String,
    pub version: String,
    pub vendor: String,
    pub url: String,
    size: u64,
    sha256: String,
    member: String,
    bytes: u64,
    exe_sha256: String,
}

pub fn catalog() -> &'static [Tool; 4] {
    static C: OnceLock<Catalog> = OnceLock::new();
    &C.get_or_init(|| {
        let c: Catalog =
            serde_json::from_str(include_str!("../components.json")).expect("components.json");
        assert_eq!(c.schema, 1);
        assert_eq!(c.version, env!("CARGO_PKG_VERSION"));
        c
    })
    .components
}

fn interrupted() -> io::Error {
    io::ErrorKind::Interrupted.into()
}
fn verify_new(w: &Worker, guard: &mut File, t: &Tool, expected: &str) -> io::Result<()> {
    let length = guard.metadata()?.len();
    if !(1024 * 1024..=96 * 1024 * 1024).contains(&length) || t.file != "yt-dlp.exe" {
        return Err(invalid());
    }
    pe_header(guard)?;
    if hash(w, guard, length)? != expected {
        return Err(invalid());
    }
    Ok(())
}

// The user explicitly chooses this folder. The signed list authorizes one
// filename only. It never supplies URLs, arguments or output paths.
fn upgrade(w: &Worker, from: &Path) -> io::Result<()> {
    let base = &w.tools.folder;
    let tool = &catalog()[0];
    let mut proof = signed::read(from, "SHA2-256SUMS.sig")?;
    proof.extend(signed::read(from, "SHA2-256SUMS")?);
    if proof.len() > 128 * 1024 {
        return Err(invalid());
    }
    let (stamp, digest) = signed::decode(&proof)?;
    let proof_target = base.join(signed::PROOF);
    if proof_target.try_exists()? {
        let current = signed::read(base, signed::PROOF)?;
        if let Ok((old, _)) = signed::decode(&current)
            && stamp <= old
        {
            return Err(invalid());
        }
    }
    let dir = tempfile::Builder::new()
        .prefix(".upgrade-")
        .tempdir_in(base)?;
    let stage = dir.path();
    let mut original = file_guard(&from.join(&tool.file))?;
    let length = original.metadata()?.len();
    if length > 96 * 1024 * 1024 || length == 0 {
        return Err(invalid());
    }
    let bin = stage.join(&tool.file);
    {
        let mut output = File::create_new(&bin)?;
        transfer(w, &mut original, &mut output, length)?;
        output.sync_all()?;
    }
    let mut lock = file_guard(&bin)?;
    verify_new(w, &mut lock, tool, &digest)?;
    let mut cmd = component(&bin, stage);
    cmd.args(["--ignore-config", "--no-plugin-dirs", "--version"]);
    let mut good = false;
    run_process(cmd, &w.cancel, Some(Duration::from_secs(22)), |line| {
        let v = line.trim();
        if v.len() >= 10
            && v.is_ascii()
            && v >= tool.version.as_str()
            && v.bytes().take(10).enumerate().all(|(i, b)| {
                if i == 4 || i == 7 {
                    b == b'.'
                } else {
                    b.is_ascii_digit()
                }
            })
        {
            good = true
        }
    })
    .map_err(|_| invalid())?;
    if !good {
        return Err(invalid());
    }
    drop(lock);
    // validate() resolves the proof next to the executable being verified.
    // Keep both in staging until they can be published and rolled back together.
    let mut record = File::create_new(stage.join(signed::PROOF))?;
    record.write_all(&proof)?;
    record.sync_all()?;
    drop(record);
    publish(w, base, stage, &[0], Some(&proof))
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
fn regular(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_attributes() & 0x400 != 0 || !meta.is_file() {
        return Err(invalid());
    }
    Ok(())
}
fn directory(dir: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(dir)?;
    if !meta.is_dir() || meta.file_attributes() & 0x400 != 0 {
        return Err(invalid());
    }
    Ok(())
}

fn file_guard(path: &Path) -> io::Result<File> {
    regular(path)?;
    File::options().read(true).share_mode(1).open(path)
}

fn executable(f: &mut File, tool: &Tool) -> io::Result<()> {
    if f.metadata()?.len() != tool.bytes {
        return Err(invalid());
    }
    pe_header(f)
}
fn pe_header(f: &mut File) -> io::Result<()> {
    f.rewind()?;
    let mut head = [0; 64];
    f.read_exact(&mut head)?;
    let offset = u32::from_le_bytes(head[60..64].try_into().unwrap());
    if &head[..2] != b"MZ" || offset > 1024 * 1024 {
        return Err(invalid());
    }
    f.seek(io::SeekFrom::Start(offset.into()))?;
    let mut pe = [0; 26];
    f.read_exact(&mut pe)?;
    if &pe[..6] != b"PE\0\0\x64\x86" || &pe[24..] != b"\x0b\x02" {
        return Err(invalid());
    }
    Ok(())
}

fn interrupted_message() -> String {
    tr(
        "Opération annulée.",
        "Operation cancelled.",
        "Operación cancelada.",
        "操作已取消。",
    )
    .into()
}

fn problem(e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::Interrupted => interrupted_message(),
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => tr(
            "Intégrité, signature ou architecture incorrecte. Reprenez les fichiers officiels.",
            "Invalid checksum, signature or architecture. Obtain the official files again.",
            "Suma, firma o arquitectura incorrecta. Obtén los archivos oficiales.",
            "校验值、签名或架构错误。请重新获取官方文件。",
        )
        .into(),
        io::ErrorKind::NotFound => tr(
            "Fichier ou version introuvable. Vérifiez le dossier ou la version officielle.",
            "File or release not found. Check the folder or the official release.",
            "No se encontró el archivo o la versión. Revisa la carpeta o la publicación oficial.",
            "找不到文件或版本，请检查文件夹或官方版本。",
        )
        .into(),
        io::ErrorKind::StorageFull => tr(
            "Espace disque insuffisant.",
            "Not enough free disk space.",
            "Espacio en disco insuficiente.",
            "磁盘空间不足。",
        )
        .into(),
        io::ErrorKind::WouldBlock => tr(
            "Une autre installation est active.",
            "Another installation is running.",
            "Ya hay otra instalación en curso.",
            "另一个安装正在进行。",
        )
        .into(),
        io::ErrorKind::PermissionDenied => tr(
            "Vérifiez les droits d’écriture et fermez les outils ouverts.",
            "Check write access and close running tools.",
            "Comprueba los permisos y cierra las herramientas en uso.",
            "请检查写入权限并关闭正在使用的工具。",
        )
        .into(),
        _ => format!(
            "{} ({})",
            tr(
                "Vérifiez la connexion, le dossier et l’espace libre",
                "Check your connection, folder and free space",
                "Comprueba la conexión, la carpeta y el espacio disponible",
                "请检查网络、文件夹及可用空间"
            ),
            e.raw_os_error()
                .map(|n| n.to_string())
                .unwrap_or_else(|| e.to_string())
        ),
    }
}

pub(super) fn configure(worker: &Worker, mode: Mode) -> super::Result<Outcome> {
    let result = manager(worker, &mode);
    if let Err(message) = &result
        && !worker.cancel.load(std::sync::atomic::Ordering::Relaxed)
    {
        // Only coarse codes; never log addresses, local paths or engine output.
        let path = worker.tools.portable.join("components.log");
        let kind = if message.contains("HTTP") {
            "http"
        } else {
            "verification-or-install"
        };
        if (!path.exists()
            || regular(&path).is_ok() && fs::metadata(&path).is_ok_and(|m| m.len() < 65536))
            && let Ok(mut log) = File::options()
                .append(true)
                .create(true)
                .custom_flags(0x00200000)
                .open(path)
        {
            let _ = writeln!(log, "{} {kind}", env!("CARGO_PKG_VERSION"));
        }
    }
    result
}

fn manager(w: &Worker, mode: &Mode) -> super::Result<Outcome> {
    let mut states = [State::Pending; 4];
    let base = &w.tools.folder;
    w.emit(Event::Phase(tr(
        "Vérification des composants…",
        "Checking components…",
        "Comprobando componentes…",
        "正在验证组件…",
    )));
    if base.try_exists().map_err(problem)? {
        safe_folder(w).map_err(problem)?;
    }
    let mut pending = Vec::new();
    for (i, t) in catalog().iter().enumerate() {
        w.check_cancel()?;
        let exe = base.join(&t.file);
        w.emit(Event::Current(i));
        states[i] = if !exe.try_exists().map_err(problem)? {
            State::Absent
        } else if validate(w, &exe, t).is_ok() {
            State::Verified
        } else {
            State::Rejected
        };
        w.emit(Event::Checked(states));
        if states[i] != State::Verified {
            pending.push(i)
        }
    }
    w.check_cancel()?;
    if matches!(mode, Mode::Check) || pending.is_empty() && !matches!(mode, Mode::Upgrade(_)) {
        return Ok(Outcome::Checked(states));
    }
    if !base.is_dir() {
        fs::create_dir(base).map_err(problem)?
    }
    safe_folder(w).map_err(problem)?;
    let _lock = File::options()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .custom_flags(0x04000000)
        .open(base.join(".installation.lock"))
        .map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                problem(io::ErrorKind::WouldBlock.into())
            } else {
                problem(e)
            }
        })?;
    if let Mode::Upgrade(folder) = mode {
        if !pending.is_empty() {
            return Err(problem(invalid()));
        }
        upgrade(w, folder).map_err(problem)?;
        return Ok(Outcome::Checked(states));
    }
    let required = pending
        .iter()
        .map(|idx| {
            let c = &catalog()[*idx];
            c.bytes + c.size
        })
        .sum::<u64>()
        + 16 * 1024 * 1024;
    if windows::free_space(base).map_err(problem)? < required {
        return Err(problem(io::ErrorKind::StorageFull.into()));
    }
    let scratch = tempfile::Builder::new()
        .prefix(".ytp-")
        .tempdir_in(base)
        .map_err(problem)?;
    let stage = scratch.path();
    let mut saved = Vec::new();
    for i in pending.iter().copied() {
        w.check_cancel()?;
        let t = &catalog()[i];
        let out = stage.join(&t.file);
        w.emit(Event::Current(i));
        let name = t.url.rsplit('/').next().unwrap();
        let archive = stage.join(name);
        let local = match mode {
            Mode::Local(from) => {
                let direct = from.join(&t.file);
                if direct.is_file() {
                    Some(direct)
                } else {
                    Some(from.join(name))
                }
            }
            _ => None,
        };
        let plain = local
            .as_ref()
            .is_some_and(|p| p.file_name() == Some(t.file.as_ref()))
            || t.member == t.file && name == t.file;
        let input = if plain { &out } else { &archive };
        if !input.is_file() {
            let mut f = File::create_new(input).map_err(problem)?;
            let expected = if plain { t.bytes } else { t.size };
            if let Some(path) = local {
                w.emit(Event::Phase(tr(
                    "Copie locale…",
                    "Copying local files…",
                    "Copiando archivos locales…",
                    "正在复制本地文件…",
                )));
                let mut src = file_guard(&path).map_err(problem)?;
                if src.metadata().map_err(problem)?.len() != expected {
                    return Err(problem(invalid()));
                }
                transfer(w, &mut src, &mut f, expected).map_err(problem)?;
            } else {
                w.emit(Event::Phase(tr(
                    "Téléchargement depuis GitHub…",
                    "Downloading from GitHub…",
                    "Descargando desde GitHub…",
                    "正在从 GitHub 下载…",
                )));
                let mut sink = Meter {
                    file: &mut f,
                    w,
                    total: expected,
                    done: 0,
                };
                windows::https_get(
                    "github.com",
                    t.url
                        .strip_prefix("https://github.com")
                        .ok_or_else(|| problem(invalid()))?,
                    true,
                    expected as usize,
                    &w.cancel,
                    &mut sink,
                )
                .map_err(problem)?;
            }
            f.sync_all().map_err(problem)?;
        }
        if !plain {
            w.emit(Event::Phase(tr(
                "Vérification de l’archive…",
                "Checking archive…",
                "Comprobando el archivo…",
                "正在验证压缩包…",
            )));
            let mut guard = file_guard(&archive).map_err(problem)?;
            if guard.metadata().map_err(problem)?.len() != t.size
                || hash(w, &mut guard, t.size).map_err(problem)? != t.sha256
            {
                return Err(problem(invalid()));
            }
            w.emit(Event::Phase(tr(
                "Extraction contrôlée…",
                "Extracting verified files…",
                "Extrayendo archivos verificados…",
                "正在提取已验证的文件…",
            )));
            extract(w, t, &mut guard, &out).map_err(problem)?;
        }
        w.emit(Event::Phase(tr(
            "Contrôle du fichier…",
            "Checking file…",
            "Comprobando archivo…",
            "正在验证文件…",
        )));
        let _guard = validate(w, &out, t).map_err(problem)?;
        probe(w, &out, t, stage)?;
        saved.push(i);
    }
    w.check_cancel()?;
    publish(w, base, stage, &saved, None).map_err(problem)?;
    Ok(Outcome::Checked([State::Verified; 4]))
}

struct Meter<'a> {
    file: &'a mut File,
    w: &'a Worker,
    done: u64,
    total: u64,
}
impl Write for Meter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.w.cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(io::Error::other("cancel"));
        }
        if self.done + buf.len() as u64 > self.total {
            return Err(invalid());
        }
        let n = self.file.write(buf)?;
        let old = self.done;
        self.done += n as u64;
        if self.done / (256 * 1024) != old / (256 * 1024) || self.done == self.total {
            self.w.emit(Event::Progress(Progress {
                fraction: Some(self.done as f32 / self.total as f32),
                ..Default::default()
            }))
        }
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
fn transfer(
    w: &Worker,
    src: &mut impl Read,
    dst: &mut impl Write,
    expected: u64,
) -> io::Result<()> {
    let mut buf = vec![0; 256 * 1024];
    let mut done = 0;
    loop {
        if w.cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(interrupted());
        }
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        done += n as u64;
        if done > expected {
            return Err(invalid());
        }
        dst.write_all(&buf[..n])?;
        w.emit(Event::Progress(Progress {
            fraction: Some(done as f32 / expected as f32),
            ..Default::default()
        }));
    }
    if done != expected {
        return Err(invalid());
    }
    Ok(())
}
fn hash(w: &Worker, f: &mut File, size: u64) -> io::Result<String> {
    f.rewind()?;
    let mut digest = Sha256::new();
    transfer(w, f, &mut digest, size)?;
    Ok(format!("{:x}", digest.finalize()))
}

fn validate(w: &Worker, path: &Path, t: &Tool) -> io::Result<File> {
    let mut guard = file_guard(path)?;
    if t.file == "yt-dlp.exe"
        && (guard.metadata()?.len() != t.bytes || hash(w, &mut guard, t.bytes)? != t.exe_sha256)
    {
        let dir = path.parent().ok_or_else(invalid)?;
        let proof = signed::read(dir, signed::PROOF)?;
        let (_, digest) = signed::decode(&proof)?;
        verify_new(w, &mut guard, t, &digest)?;
        return Ok(guard);
    }
    executable(&mut guard, t)?;
    if t.file != "yt-dlp.exe" && hash(w, &mut guard, t.bytes)? != t.exe_sha256 {
        return Err(invalid());
    }
    if t.file == "deno.exe" {
        windows::trusted_signature(path)?
    }
    Ok(guard)
}

// Only the fixed, hashed ZIPs in the catalogue are accepted. Never turn
// archive paths into output paths. ZIP64 and encrypted entries are unsupported.
fn word(buf: &[u8], n: usize) -> io::Result<usize> {
    Ok(u16::from_le_bytes(buf.get(n..n + 2).ok_or_else(invalid)?.try_into().unwrap()) as usize)
}
fn dword(buf: &[u8], n: usize) -> io::Result<usize> {
    Ok(word(buf, n)? | (word(buf, n + 2)? << 16))
}
fn member(zip: &mut File, t: &Tool) -> io::Result<u64> {
    let len = zip.metadata()?.len();
    let mut end = [0; 22];
    zip.seek(io::SeekFrom::End(-22))?;
    zip.read_exact(&mut end)?;
    if !end.starts_with(b"PK\x05\x06") || word(&end, 20)? != 0 || word(&end, 10)? > 4096 {
        return Err(invalid());
    }
    let central = dword(&end, 16)?;
    if (central + dword(&end, 12)? + 22) as u64 != len {
        return Err(invalid());
    }
    zip.seek(io::SeekFrom::Start(central as u64))?;
    let mut found = None;
    for _ in 0..word(&end, 10)? {
        let mut h = [0; 46];
        zip.read_exact(&mut h)?;
        if !h.starts_with(b"PK\x01\x02") {
            return Err(invalid());
        }
        let mut name = vec![0; word(&h, 28)?];
        zip.read_exact(&mut name)?;
        zip.seek(io::SeekFrom::Current(
            (word(&h, 30)? + word(&h, 32)?) as i64,
        ))?;
        if name != t.member.as_bytes() {
            continue;
        }
        if found.is_some()
            || word(&h, 10)? != 8
            || word(&h, 8)? & 1 != 0
            || dword(&h, 24)? as u64 != t.bytes
            || (word(&h, 40)? & 0xf000) == 0xa000
        {
            return Err(invalid());
        }
        let back = zip.stream_position()?;
        zip.seek(io::SeekFrom::Start(dword(&h, 42)? as u64))?;
        let mut local = [0; 30];
        zip.read_exact(&mut local)?;
        if !local.starts_with(b"PK\x03\x04")
            || word(&local, 8)? != 8
            || word(&local, 26)? != name.len()
        {
            return Err(invalid());
        }
        zip.read_exact(&mut name)?;
        if name != t.member.as_bytes() {
            return Err(invalid());
        }
        let start = zip.stream_position()? + word(&local, 28)? as u64;
        let packed = dword(&h, 20)? as u64;
        if start + packed > central as u64 {
            return Err(invalid());
        }
        found = Some((start, packed));
        zip.seek(io::SeekFrom::Start(back))?;
    }
    let (start, packed) = found.ok_or_else(invalid)?;
    zip.seek(io::SeekFrom::Start(start))?;
    Ok(packed)
}

fn extract(w: &Worker, t: &Tool, guard: &mut File, out: &Path) -> io::Result<()> {
    let packed = member(guard, t)?;
    let mut deflate = flate2::read::DeflateDecoder::new(guard.take(packed));
    let mut dest = File::create_new(out)?;
    transfer(w, &mut deflate, &mut dest, t.bytes)?;
    dest.sync_all()
}

fn probe(w: &Worker, path: &Path, t: &Tool, cwd: &Path) -> super::Result<()> {
    let mut cmd = component(path, cwd);
    if t.file.starts_with("ff") {
        cmd.arg("-version");
    } else {
        if t.file == "deno.exe" {
            cmd.arg("--version");
        } else {
            cmd.args(["--ignore-config", "--no-plugin-dirs", "--version"]);
        }
    }
    let mut matches = false;
    run_process(cmd, &w.cancel, Some(Duration::from_secs(22)), |line| {
        if line
            .split_whitespace()
            .any(|token| token == t.version || token.starts_with(&format!("{}-", t.version)))
        {
            matches = true
        }
    })?;
    if !matches {
        return Err(problem(invalid()));
    }
    Ok(())
}

// Keep the old contents until the entire batch has passed its smoke checks.
// Each destination is replaced atomically on its own volume.
fn publish(
    w: &Worker,
    base: &Path,
    stage: &Path,
    indices: &[usize],
    proof: Option<&[u8]>,
) -> io::Result<()> {
    if proof.is_some() && indices != [0] {
        return Err(invalid());
    }
    // Never discard the only copy of an earlier failed rollback.
    if fs::read_dir(base)?.any(|item| {
        item.is_ok_and(|entry| entry.file_name().to_string_lossy().starts_with(".restore-"))
    }) {
        return Err(io::Error::other(tr(
            "Une restauration reste en attente dans .restore-.",
            "A recovery is pending in .restore-.",
            "Hay una restauración pendiente en .restore-.",
            "请先完成 .restore- 中的恢复。",
        )));
    }
    let mut replaced: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let restore = tempfile::Builder::new()
        .prefix(".restore-")
        .tempdir_in(base)?;
    let result = (|| -> io::Result<()> {
        let mut replace = |name: &str| -> io::Result<()> {
            w.check_cancel().map_err(|_| interrupted())?;
            let target = base.join(name);
            let backup = if target.try_exists()? {
                regular(&target)?;
                let backup = restore.path().join(name);
                fs::hard_link(&target, &backup)
                    .or_else(|_| fs::copy(&target, &backup).map(|_| ()))?;
                Some(backup)
            } else {
                None
            };
            windows::move_file(&stage.join(name), &target, backup.is_some())?;
            replaced.push((target, backup));
            Ok(())
        };
        for i in indices {
            let t = &catalog()[*i];
            // Recheck the staged executable while its detached proof is still present.
            drop(validate(w, &stage.join(&t.file), t)?);
            replace(&t.file)?;
        }
        if let Some(record) = proof {
            if signed::read(stage, signed::PROOF)? != record {
                return Err(invalid());
            }
            replace(signed::PROOF)?;
        }
        w.check_cancel().map_err(|_| interrupted())?;
        let _guards = guard_all(w)?;
        if let Some(record) = proof
            && signed::read(base, signed::PROOF)? != record
        {
            return Err(invalid());
        }
        Ok(())
    })();
    if result.is_err() {
        let mut failed = false;
        for (dst, old) in replaced.into_iter().rev() {
            let rollback = match old {
                Some(path) => windows::move_file(&path, &dst, true),
                None => fs::remove_file(dst),
            };
            failed |= rollback.is_err();
        }
        if failed {
            let _ = restore.keep();
            return Err(io::Error::other(tr(
                "Restauration incomplète : conservez le dossier .restore-.",
                "Incomplete rollback: keep the .restore- folder.",
                "Restauración incompleta: conserva la carpeta .restore-.",
                "回滚不完整，请保留 .restore- 文件夹。",
            )));
        }
    }
    result
}

fn safe_folder(w: &Worker) -> io::Result<()> {
    directory(&w.tools.folder)?;
    for entry in fs::read_dir(&w.tools.folder)? {
        let entry = entry?;
        if entry
            .path()
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("dll"))
        {
            return Err(invalid());
        }
    }
    Ok(())
}
pub(super) fn guard_all(w: &Worker) -> io::Result<Vec<File>> {
    safe_folder(w)?;
    catalog()
        .iter()
        .map(|t| validate(w, &w.tools.folder.join(&t.file), t))
        .collect()
}

// Former NSIS versions renamed the entire tools folder to nsXXXXX.tmp.previous-tools.
// Only discard known, byte-identical copies. Never recurse, follow links or remove
// unknown files, edited executables, preferences, or signed imports.
fn legacy_name(value: &str) -> bool {
    let Some(stem) = value.strip_suffix(".tmp.previous-tools") else {
        return false;
    };
    let bytes = stem.as_bytes();
    bytes.len() == 7
        && bytes.starts_with(b"ns")
        && bytes[2].is_ascii_alphanumeric()
        && bytes[3..].iter().all(u8::is_ascii_hexdigit)
}

fn prune_duplicates(w: &Worker, old: &Path) -> io::Result<()> {
    directory(old)?;
    for item in catalog() {
        let path = old.join(&item.file);
        if !path.try_exists()? {
            continue;
        }
        let mut f = file_guard(&path)?;
        if f.metadata()?.len() != item.bytes || hash(w, &mut f, item.bytes)? != item.exe_sha256 {
            continue;
        }
        let current = w.tools.folder.join(&item.file);
        if item.file == "yt-dlp.exe"
            && (fs::metadata(&current)?.len() != item.bytes
                || hash(w, &mut file_guard(&current)?, item.bytes)? != item.exe_sha256)
        {
            continue;
        }
        drop(f);
        fs::remove_file(path)?;
    }
    // A personal file, even one in a backup, keeps this directory alive.
    if fs::read_dir(old)?.next().is_none() {
        fs::remove_dir(old)?;
    }
    Ok(())
}

pub(super) fn check_bundle(w: &Worker) -> io::Result<()> {
    let base = &w.tools.portable;
    directory(base)?;
    if fs::read(base.join("components.json"))? != include_bytes!("../components.json") {
        return Err(invalid());
    }
    let _locked = guard_all(w)?;
    // Maintenance is best-effort, and only after validation of the replacement.
    for entry in fs::read_dir(base)?.flatten() {
        if entry.file_name().to_str().is_some_and(legacy_name) {
            let _ = prune_duplicates(w, &entry.path());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogue_has_only_individual_qualified_assets() {
        let data = catalog();
        assert_eq!(data.len(), 4);
        let mut names = std::collections::BTreeSet::new();
        for tool in data {
            assert!(names.insert(&tool.file));
            assert_eq!(tool.sha256.len(), 64);
            assert_eq!(tool.exe_sha256.len(), 64);
            assert!(tool.url.starts_with("https://github.com/"));
            assert!(!tool.url.contains("/latest"));
            assert!(
                tool.url.contains(&format!("/{}/", tool.version))
                    || tool.url.contains(&format!("/v{}/", tool.version))
            );
            assert!(
                !tool.member.contains("..")
                    && !tool.member.contains('\\')
                    && !tool.member.starts_with('/')
            );
            assert!(tool.member.ends_with(&tool.file));
            assert_eq!(
                Path::new(&tool.file).file_name().unwrap(),
                tool.file.as_str()
            );
        }
        assert_eq!(data[1].url, data[2].url);
        assert_ne!(data[1].exe_sha256, data[2].exe_sha256);
    }

    #[test]
    fn a_truncated_or_oversized_zip_and_a_fake_pe_fail_closed() {
        let mut f = tempfile::tempfile().unwrap();
        f.write_all(b"MZ").unwrap();
        assert!(executable(&mut f, &catalog()[0]).is_err());
        assert!(member(&mut f, &catalog()[2]).is_err());
        f.set_len(170).unwrap();
        assert!(member(&mut f, &catalog()[3]).is_err());
    }

    fn world(root: &Path) -> Worker {
        let (sender, _) = std::sync::mpsc::channel();
        Worker {
            tools: super::super::Tools {
                portable: root.to_path_buf(),
                folder: root.join("outils"),
            },
            cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            sender,
            context: eframe::egui::Context::default(),
        }
    }

    #[test]
    fn incomplete_source_requires_a_fresh_transfer() {
        let temp = tempfile::tempdir().unwrap();
        let worker = world(temp.path());
        let mut partial = Vec::new();
        assert!(transfer(&worker, &mut &b"abc"[..], &mut partial, 6).is_err());
        assert_eq!(partial, b"abc");
        let mut fresh = Vec::new();
        transfer(&worker, &mut &b"abcdef"[..], &mut fresh, 6).unwrap();
        assert_eq!(fresh, b"abcdef");
        assert!(configure(&worker, Mode::Local(temp.path().join("unavailable"))).is_err());
        assert!(matches!(
            configure(&worker, Mode::Check).unwrap(),
            Outcome::Checked([State::Absent, State::Absent, State::Absent, State::Absent])
        ));
    }

    #[test]
    #[ignore = "YOUTUBE_TEST_TOOLS: qualified tools in a local directory"]
    fn rollback_and_retry() {
        let temp = tempfile::tempdir().unwrap();
        let worker = world(temp.path());
        let base = &worker.tools.folder;
        let local = PathBuf::from(std::env::var_os("YOUTUBE_TEST_TOOLS").unwrap());
        fs::create_dir(base).unwrap();
        let stage = tempfile::tempdir_in(temp.path()).unwrap();
        let name = &catalog()[0].file;
        fs::copy(local.join(name), stage.path().join(name)).unwrap();
        fs::write(base.join(name), b"previous").unwrap();
        assert!(publish(&worker, base, stage.path(), &[0, 1], None).is_err());
        assert_eq!(fs::read(base.join(name)).unwrap(), b"previous");
        assert!(!stage.path().join(name).exists());
        configure(&worker, Mode::Local(local)).unwrap();
        assert_eq!(guard_all(&worker).unwrap().len(), 4);
    }
    #[test]
    fn offline_failure_and_cancel_leave_old_files_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let w = world(tmp.path());
        fs::create_dir(&w.tools.folder).unwrap();
        let first = &catalog()[0];
        let original = w.tools.folder.join(&first.file);
        fs::write(&original, b"original").unwrap();
        let local = tmp.path().join(&first.file);
        File::create_new(&local)
            .unwrap()
            .set_len(first.bytes)
            .unwrap();
        assert!(configure(&w, Mode::Local(tmp.path().into())).is_err());
        assert_eq!(fs::read(&original).unwrap(), b"original");
        assert_eq!(fs::read_dir(&w.tools.folder).unwrap().count(), 1);
        w.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(configure(&w, Mode::Online).is_err());
        assert_eq!(fs::read(&original).unwrap(), b"original");
    }

    #[test]
    #[ignore = "GitHub HTTPS, Windows x64, private temporary directory"]
    fn official_install_repair_reuse() {
        let temp = tempfile::tempdir().unwrap();
        let worker = world(temp.path());
        let folder = &worker.tools.folder;
        assert!(matches!(
            configure(&worker, Mode::Check).unwrap(),
            Outcome::Checked([State::Absent, State::Absent, State::Absent, State::Absent])
        ));
        assert!(!folder.exists());
        configure(&worker, Mode::Online).unwrap();
        let path = folder.join(&catalog()[0].file);
        let first = fs::metadata(&path).unwrap().modified().unwrap();
        fs::write(folder.join(&catalog()[2].file), b"bad").unwrap();
        let prev = folder.join(&catalog()[1].file);
        let mtime = fs::metadata(&prev).unwrap().modified().unwrap();
        configure(&worker, Mode::Online).unwrap();
        assert_eq!(fs::metadata(&prev).unwrap().modified().unwrap(), mtime);
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), first);
        assert_eq!(guard_all(&worker).unwrap().len(), 4);
        configure(&worker, Mode::Local(temp.path().join("missing"))).unwrap();
        assert_eq!(fs::read_dir(folder).unwrap().count(), 4);
    }
    #[test]
    #[ignore = "YOUTUBE_SIGNED_DIR: official yt-dlp detached checksum signature"]
    fn signed_sums() {
        let dir = PathBuf::from(std::env::var_os("YOUTUBE_SIGNED_DIR").unwrap());
        let mut data = signed::read(&dir, "SHA2-256SUMS.sig").unwrap();
        data.extend(signed::read(&dir, "SHA2-256SUMS").unwrap());
        let (_, h) = signed::decode(&data).unwrap();
        assert_eq!(h, catalog()[0].exe_sha256);
        let last = data.len() - 1;
        data[last] ^= 1;
        assert!(signed::decode(&data).is_err());
        assert!(signed::decode(&data[..100]).is_err());
    }
    #[test]
    #[ignore = "YOUTUBE_TEST_TOOLS, YOUTUBE_SIGNED_DIR and YOUTUBE_UPDATE_DIR: two official Windows releases"]
    fn signed_update_publishes_and_rolls_back_both_files() {
        let temp = tempfile::tempdir().unwrap();
        let worker = world(temp.path());
        let local = PathBuf::from(std::env::var_os("YOUTUBE_TEST_TOOLS").unwrap());
        let initial = PathBuf::from(std::env::var_os("YOUTUBE_SIGNED_DIR").unwrap());
        let folder = PathBuf::from(std::env::var_os("YOUTUBE_UPDATE_DIR").unwrap());
        let base = &worker.tools.folder;
        configure(&worker, Mode::Local(local)).unwrap();
        let exe = base.join(&catalog()[0].file);
        let target = base.join(signed::PROOF);
        let proof = |dir: &Path| {
            let mut proof = signed::read(dir, "SHA2-256SUMS.sig").unwrap();
            proof.extend(signed::read(dir, "SHA2-256SUMS").unwrap());
            proof
        };
        let old = proof(&initial);
        let new = proof(&folder);
        let (old_time, old_hash) = signed::decode(&old).unwrap();
        let (new_time, new_hash) = signed::decode(&new).unwrap();
        assert_eq!(old_hash, catalog()[0].exe_sha256);
        assert!(new_time > old_time && new_hash != old_hash);
        let digest = || {
            let mut file = File::open(&exe).unwrap();
            let size = file.metadata().unwrap().len();
            hash(&worker, &mut file, size).unwrap()
        };
        let clean = || {
            assert!(
                fs::read_dir(base).unwrap().all(|e| !e
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with('.'))
            );
        };
        fs::write(&target, &old).unwrap();
        // Windows permits a read but denies replacement of the locked proof.
        let held = file_guard(&target).unwrap();
        assert!(configure(&worker, Mode::Upgrade(folder.clone())).is_err());
        drop(held);
        assert_eq!(signed::read(base, signed::PROOF).unwrap(), old);
        assert_eq!(digest(), old_hash);
        clean();
        // Force final validation to fail after both moves, with no prior proof.
        fs::remove_file(&target).unwrap();
        let other = base.join(&catalog()[1].file);
        let saved = temp.path().join("hold");
        fs::rename(&other, &saved).unwrap();
        assert!(upgrade(&worker, &folder).is_err());
        fs::rename(&saved, &other).unwrap();
        assert!(!target.exists());
        assert_eq!(digest(), old_hash);
        clean();
        configure(&worker, Mode::Upgrade(folder.clone())).unwrap();
        assert_eq!(digest(), new_hash);
        assert_eq!(signed::read(base, signed::PROOF).unwrap(), new);
        assert_eq!(guard_all(&world(temp.path())).unwrap().len(), 4);
        for source in [folder, initial] {
            assert!(upgrade(&worker, &source).is_err());
        }
        assert_eq!(digest(), new_hash);
        assert_eq!(signed::read(base, signed::PROOF).unwrap(), new);
        clean();
    }
    #[test]
    fn backup_name_is_specific() {
        assert!(legacy_name("nsa01Bf.tmp.previous-tools"));
        for other in [
            "outils.previous-tools",
            "perso.tmp.previous-tools",
            "nsx1234.tmp.previous-tools.1",
            "nsx1234.txt.previous-tools",
        ] {
            assert!(!legacy_name(other));
        }
    }

    #[test]
    #[ignore = "YOUTUBE_TEST_TOOLS: real offline tools"]
    fn only_known_legacy_copies_are_retired() {
        let temp = tempfile::tempdir().unwrap();
        let worker = world(temp.path());
        let local = PathBuf::from(std::env::var_os("YOUTUBE_TEST_TOOLS").unwrap());
        configure(&worker, Mode::Local(local)).unwrap();
        fs::write(
            temp.path().join("components.json"),
            include_bytes!("../components.json"),
        )
        .unwrap();
        let old = temp.path().join("nsa0B13.tmp.previous-tools");
        fs::create_dir(&old).unwrap();
        let original = &catalog()[0].file;
        fs::hard_link(worker.tools.folder.join(original), old.join(original)).unwrap();
        let user = old.join("clip.mp4");
        fs::write(&user, b"untouched").unwrap();
        let other = old.join(&catalog()[1].file);
        fs::write(&other, b"custom").unwrap();
        let missing = worker.tools.folder.join(&catalog()[3].file);
        let held = temp.path().join("spare");
        fs::rename(&missing, &held).unwrap();
        assert!(check_bundle(&worker).is_err());
        assert!(old.join(original).exists());
        fs::rename(&held, &missing).unwrap();
        check_bundle(&worker).unwrap();
        assert!(!old.join(original).exists());
        assert_eq!(fs::read(&user).unwrap(), b"untouched");
        assert_eq!(fs::read(&other).unwrap(), b"custom");
        assert_eq!(guard_all(&worker).unwrap().len(), 4);
    }
}
