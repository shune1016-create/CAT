//! .CAT 언어 데이터베이스
//!
//! .CAT 파일은 zip 이다. 안에는 manifest.json 과, manifest 의 "files" 가 가리키는 JSON 파일들이 있다.
//!
//! ```json
//! { "format": 1, "id": "cat-core", "kind": "core", "name": "...", "version": "2026.12.15",
//!   "files": { "d-bleas": "bleas.json", "d-vocab": "vocab.json", ... } }
//! ```
//!
//! 앱은 데이터베이스 폴더들(설치 폴더의 database, 쓸 수 없으면 사용자 데이터 폴더의 database)과
//! 앱에 들어 있는 기본 데이터베이스를 모두 보고, 같은 id 끼리는 버전이 가장 높은 것을 쓴다.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

pub const EXT: &str = "CAT";
const MAX_FILE: u64 = 200 * 1024 * 1024;

/// 앱에 들어 있는 기본 데이터베이스 (폴더에서 아무것도 못 찾았을 때, 그리고 Android 용)
pub static BUNDLED: &[u8] = include_bytes!("../../database/cat-core.CAT");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub id: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub built: String,
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

fn default_kind() -> String {
    "core".into()
}

#[derive(Debug, Clone, Serialize)]
pub struct DbInfo {
    #[serde(flatten)]
    pub manifest: Manifest,
    /// 어디서 읽었는지: 파일 경로, 또는 "(앱 내장)"
    pub source: String,
}

#[derive(Debug, Serialize)]
pub struct Loaded {
    pub info: DbInfo,
    /// 태그 id ("d-bleas" …) → JSON 텍스트
    pub data: BTreeMap<String, String>,
}

/// 버전 비교: 점으로 나눈 숫자 조각끼리 (2026.12.15 < 2026.12.16 < 2026.12.16.1)
pub fn cmp_version(a: &str, b: &str) -> std::cmp::Ordering {
    let parts = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    parts(a).cmp(&parts(b))
}

fn read_manifest_from(z: &mut zip::ZipArchive<Cursor<&[u8]>>) -> Result<Manifest, String> {
    let mut s = String::new();
    z.by_name("manifest.json")
        .map_err(|_| "manifest.json 이 없어요 (.CAT 파일이 아닌 것 같아요)".to_string())?
        .read_to_string(&mut s)
        .map_err(|e| format!("manifest.json 을 못 읽었어요: {e}"))?;
    let m: Manifest = serde_json::from_str(&s).map_err(|e| format!("manifest.json 형식이 틀렸어요: {e}"))?;
    if m.format != 1 {
        return Err(format!("이 앱이 모르는 데이터베이스 형식이에요 (format {}). 앱을 업데이트해 주세요.", m.format));
    }
    if m.id.is_empty() || !m.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("데이터베이스 id 가 올바르지 않아요".into());
    }
    Ok(m)
}

/// 바이트에서 manifest 만 확인 (모든 파일이 들어 있는지까지 본다)
pub fn inspect(bytes: &[u8]) -> Result<Manifest, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "zip 형식이 아니에요 (.CAT 파일이 아닌 것 같아요)".to_string())?;
    let m = read_manifest_from(&mut z)?;
    for f in m.files.values() {
        z.by_name(f).map_err(|_| format!("데이터베이스 안에 {f} 가 없어요"))?;
    }
    Ok(m)
}

/// 바이트에서 전부 읽기
pub fn load_bytes(bytes: &[u8], source: String) -> Result<Loaded, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("zip 을 못 열었어요: {e}"))?;
    let m = read_manifest_from(&mut z)?;
    let mut data = BTreeMap::new();
    for (tag, f) in &m.files {
        let mut s = String::new();
        z.by_name(f)
            .map_err(|_| format!("데이터베이스 안에 {f} 가 없어요"))?
            .read_to_string(&mut s)
            .map_err(|e| format!("{f} 를 못 읽었어요: {e}"))?;
        data.insert(tag.clone(), s);
    }
    Ok(Loaded { info: DbInfo { manifest: m, source }, data })
}

fn is_cat_file(p: &Path) -> bool {
    p.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case(EXT)).unwrap_or(false)
}

/// 폴더들과 내장 데이터베이스의 manifest 목록 (같은 id 는 가장 높은 버전만)
pub fn scan(dirs: &[PathBuf]) -> Vec<(DbInfo, Option<PathBuf>)> {
    let mut best: BTreeMap<String, (DbInfo, Option<PathBuf>)> = BTreeMap::new();
    let mut offer = |info: DbInfo, path: Option<PathBuf>| {
        let keep = match best.get(&info.manifest.id) {
            Some((old, _)) => cmp_version(&info.manifest.version, &old.manifest.version).is_gt(),
            None => true,
        };
        if keep {
            best.insert(info.manifest.id.clone(), (info, path));
        }
    };
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if !is_cat_file(&p) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&p) else { continue };
            if let Ok(m) = inspect(&bytes) {
                offer(DbInfo { manifest: m, source: p.display().to_string() }, Some(p));
            }
        }
    }
    // 내장본은 마지막: 폴더에 같은 버전이 있으면 폴더 쪽을 보여 준다
    if let Ok(m) = inspect(BUNDLED) {
        offer(DbInfo { manifest: m, source: "(앱 내장)".into() }, None);
    }
    best.into_values().collect()
}

/// 폴더에 쓸 수 있는지 (만들어 보고 지워 봄)
pub fn writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".cat-write-test");
    let ok = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// 바이트를 확인한 뒤 폴더에 <id>.CAT 로 저장. 같은 id 의 옛 파일은 덮어쓴다.
pub fn install_bytes(bytes: &[u8], dir: &Path) -> Result<Manifest, String> {
    if bytes.len() as u64 > MAX_FILE {
        return Err("파일이 너무 커요".into());
    }
    let m = inspect(bytes)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("데이터베이스 폴더를 못 만들었어요: {e}"))?;
    let target = dir.join(format!("{}.{}", m.id, EXT));
    let tmp = dir.join(format!("{}.{}.part", m.id, EXT));
    std::fs::write(&tmp, bytes).map_err(|e| format!("데이터베이스 폴더에 못 썼어요: {e}"))?;
    std::fs::rename(&tmp, &target).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("데이터베이스를 못 옮겼어요: {e}")
    })?;
    Ok(m)
}

pub fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("파일을 못 찾았어요: {e}"))?;
    if meta.len() > MAX_FILE {
        return Err("파일이 너무 커요".into());
    }
    std::fs::read(path).map_err(|e| format!("파일을 못 읽었어요: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(cmp_version("2026.12.15", "2026.12.16").is_lt());
        assert!(cmp_version("2026.12.16.1", "2026.12.16").is_gt());
        assert!(cmp_version("2026.12.9", "2026.12.10").is_lt());
    }

    #[test]
    fn bundled_loads() {
        let l = load_bytes(BUNDLED, "test".into()).unwrap();
        assert_eq!(l.info.manifest.id, "cat-core");
        assert!(l.data.contains_key("d-bleas"));
    }

    #[test]
    fn install_and_scan() {
        let dir = std::env::temp_dir().join(format!("cat-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let m = install_bytes(BUNDLED, &dir).unwrap();
        assert!(dir.join(format!("{}.CAT", m.id)).exists());
        let found = scan(&[dir.clone()]);
        assert_eq!(found.len(), 1);
        assert!(install_bytes(b"not a zip", &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
