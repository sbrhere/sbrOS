use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn version(s: &str) -> Option<[u32; 3]> {
    let mut v = [0; 3];
    let mut it = s.split('.');
    for out in &mut v {
        let n = it.next()?;
        *out = n.parse().ok()?;
        if n != out.to_string() {
            return None;
        }
    }
    it.next().is_none().then_some(v)
}
#[derive(Debug)]
pub struct Asset {
    pub tag: String,
    pub id: Option<u64>,
    pub size: usize,
    pub digest: String,
}
pub fn parse(raw: &[u8], current: &str) -> Result<Option<Asset>, ()> {
    let v: Value = serde_json::from_slice(raw).map_err(|_| ())?;
    if v["draft"] != false
        || v["prerelease"] != false
        || v["author"]["id"] != 41898282
        || v["author"]["login"] != "github-actions[bot]"
    {
        return Err(());
    }
    let tag = v["tag_name"].as_str().ok_or(())?;
    let target = version(tag.strip_prefix('v').ok_or(())?).ok_or(())?;
    if target <= version(current).ok_or(())? {
        return Ok(None);
    }
    let asset = v["assets"]
        .as_array()
        .ok_or(())?
        .iter()
        .find(|a| a["name"] == "simo-island.exe" && a["state"] == "uploaded")
        .ok_or(())?;
    let size = asset["size"].as_u64().ok_or(())?;
    let hash = asset["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .ok_or(())?;
    if !(1024..=16777216).contains(&size)
        || hash.len() != 64
        || !hash.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(());
    }
    Ok(Some(Asset {
        tag: tag.into(),
        id: asset["id"].as_u64(),
        size: size as usize,
        digest: hash.into(),
    }))
}
impl Asset {
    pub fn valid(&self, bytes: &[u8]) -> bool {
        bytes.len() == self.size
            && bytes.starts_with(b"MZ")
            && format!("{:x}", Sha256::digest(bytes)) == self.digest
    }
}
pub fn stage(path: &Path, data: &[u8], asset: &Asset) -> io::Result<PathBuf> {
    if !asset.valid(data) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let temp = path.with_extension(format!("{}.{}.part", asset.tag, std::process::id()));
    let mut f = fs::File::create_new(&temp)?;
    let result = (|| -> io::Result<()> {
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        if !asset.valid(&fs::read(&temp)?) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    Ok(temp)
}
pub fn replace(path: &Path, temp: &Path, backup: &Path) -> io::Result<()> {
    if backup.exists() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(path, backup)?;
    if let Err(e) = fs::rename(temp, path) {
        fs::rename(backup, path)?;
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> (Value, Vec<u8>) {
        let mut data = vec![0; 2048];
        data[..2].copy_from_slice(b"MZ");
        (
            serde_json::json!({"draft":false,"prerelease":false,"author":{"login":"github-actions[bot]","id":41898282},"tag_name":"v0.10.0","assets":[{"name":"simo-island.exe","state":"uploaded","size":2048,"digest":format!("sha256:{:x}",Sha256::digest(&data))}]}),
            data,
        )
    }
    #[test]
    fn versions() {
        let (mut v, _) = sample();
        assert!(parse(v.to_string().as_bytes(), "0.9.0").unwrap().is_some());
        for cur in ["0.10.0", "1.0.0"] {
            assert!(parse(v.to_string().as_bytes(), cur).unwrap().is_none());
        }
        for tag in ["v1.2.0-rc", "v../x", "v01.0.0", "v1.2.3.4"] {
            v["tag_name"] = tag.into();
            assert!(parse(v.to_string().as_bytes(), "0.1.0").is_err());
        }
    }
    #[test]
    fn metadata() {
        for key in ["draft", "prerelease", "author", "assets"] {
            let (mut v, _) = sample();
            v[key] = true.into();
            assert!(parse(v.to_string().as_bytes(), "0.1.0").is_err());
        }
    }
    #[test]
    fn interrupted() {
        let (v, mut d) = sample();
        let a = parse(v.to_string().as_bytes(), "0.1.0").unwrap().unwrap();
        let dir = std::env::temp_dir().join(format!("windos-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let exe = dir.join("app.exe");
        let backup = dir.join("old.exe");
        fs::write(&exe, b"original").unwrap();
        assert!(stage(&exe, &d[..200], &a).is_err());
        d[5] = 1;
        assert!(stage(&exe, &d, &a).is_err());
        d[5] = 0;
        assert!(replace(&exe, &dir.join("missing"), &backup).is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"original");
        let temp = stage(&exe, &d, &a).unwrap();
        replace(&exe, &temp, &backup).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), d);
        assert_eq!(fs::read(&backup).unwrap(), b"original");
        fs::remove_dir_all(dir).unwrap();
    }
}
