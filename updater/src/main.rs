use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

const REPO: &str = "RCPrevidi/Metro-Exodus-Ultimate";
const ZIP_PREFIX: &str = "Metro-Exodus-Ultimate-";
const SETTINGS: &str = "MetroExodusUltimate.ini";
const VERSION_FILE: &str = "VERSION.txt";
const MODS_FILE: &str = "MODS.txt";
const UPDATED: i32 = 10;

fn version(s: &str) -> Option<Vec<u32>> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    if s.is_empty() { return None; }
    s.split('.').map(|p| p.parse::<u32>().ok()).collect()
}
fn newer(a: &[u32], b: &[u32]) -> bool {
    let n = a.len().max(b.len());
    let at = |v: &[u32], i: usize| v.get(i).copied().unwrap_or(0);
    for i in 0..n {
        if at(a, i) != at(b, i) { return at(a, i) > at(b, i); }
    }
    false
}
fn pick_zip(release: &serde_json::Value, ver: &str) -> Option<(String, String)> {
    let want = format!("{ZIP_PREFIX}{ver}.zip");
    release["assets"].as_array()?.iter().find(|a| a["name"].as_str() == Some(want.as_str())).and_then(|a| {
        let url = a["browser_download_url"].as_str()?.to_string();
        let sum = a["digest"].as_str()?.strip_prefix("sha256:")?.to_ascii_lowercase();
        (sum.len() == 64 && sum.chars().all(|c| c.is_ascii_hexdigit())).then_some((url, sum))
    })
}
fn supports(mods_txt: &str, mod_version: &str) -> bool {
    let want = version(mod_version);
    want.is_some() && mods_txt.lines().map(|l| l.split('#').next().unwrap_or("").trim()).filter(|l| !l.is_empty()).any(|l| version(l) == want)
}
fn switched_off(ini: &str) -> bool {
    ini.lines().any(|l| {
        let l = l.split('#').next().unwrap_or("");
        let mut kv = l.splitn(2, '=');
        kv.next().map(str::trim) == Some("auto_update") && kv.next().and_then(|v| v.trim().parse::<f32>().ok()).is_some_and(|v| v <= 0.0)
    })
}
fn hex(d: &[u8]) -> String { d.iter().map(|b| format!("{b:02x}")).collect() }
#[derive(Debug, PartialEq)]
enum Put {
    Keep,
    Beside,
    Myself,
    Replace,
}
fn plan(name: &str, settings_there: bool, me: &str) -> Put {
    if name.eq_ignore_ascii_case(SETTINGS) && settings_there { Put::Keep }
    else if name.to_ascii_lowercase().ends_with(".cmd") { Put::Beside }
    else if name.eq_ignore_ascii_case(me) { Put::Myself }
    else { Put::Replace }
}

fn say(s: &str) { println!(" Metro Exodus Ultimate: {s}"); }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let modv = args.iter().position(|a| a == "--mod").and_then(|i| args.get(i + 1)).cloned();
    match run(modv.as_deref()) {
        Ok(true) => std::process::exit(UPDATED),
        Ok(false) => {}
        Err(e) => say(&format!("no update this time ({e})")),
    }
}

fn run(mod_dir: Option<&str>) -> Result<bool, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let here = exe.parent().ok_or("no folder")?.to_path_buf();
    let me = exe.file_name().and_then(|n| n.to_str()).unwrap_or("updater.exe").to_string();
    if std::fs::read_to_string(here.join(SETTINGS)).is_ok_and(|s| switched_off(&s)) { return Ok(false); }
    let mine = std::fs::read_to_string(here.join(VERSION_FILE)).ok().and_then(|s| version(&s)).unwrap_or_else(|| version(env!("CARGO_PKG_VERSION")).unwrap());
    let mod_version = mod_dir
        .and_then(|d| std::fs::read_to_string(Path::new(d).join("version.json")).ok())
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["version"].as_str().map(str::to_string))
        .ok_or("the mod's version.json was not read")?;

    let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let agent: ureq::Agent = ureq::Agent::config_builder().tls_config(tls.clone()).timeout_global(Some(Duration::from_secs(5))).build().into();
    let url = std::env::var("METRO_ULTIMATE_RELEASES").unwrap_or_else(|_| format!("https://api.github.com/repos/{REPO}/releases/latest"));
    let text = agent.get(&url).header("User-Agent", "Metro-Exodus-Ultimate-updater").header("Accept", "application/vnd.github+json")
        .call().map_err(|e| e.to_string())?.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let release: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let tag = release["tag_name"].as_str().ok_or("no release")?;
    let new = version(tag).ok_or("a release tag that is no version")?;
    if !newer(&new, &mine) { return Ok(false); }
    let ver = tag.trim_start_matches(['v', 'V']).to_string();
    let (zip_url, sum) = pick_zip(&release, &ver).ok_or("the release has no zip with a sha256")?;

    say(&format!("version {ver} is out; downloading it"));
    let big: ureq::Agent = ureq::Agent::config_builder().tls_config(tls).timeout_global(Some(Duration::from_secs(60))).build().into();
    let bytes = big.get(&zip_url).header("User-Agent", "Metro-Exodus-Ultimate-updater").call().map_err(|e| e.to_string())?
        .body_mut().with_config().limit(64 << 20).read_to_vec().map_err(|e| e.to_string())?;
    if hex(&Sha256::digest(&bytes)) != sum { return Err("the download is not what GitHub says it is".into()); }

    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut files: Vec<(String, Vec<u8>)> = vec![];
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        if !f.is_file() { continue; }
        let Some(p) = f.enclosed_name() else { return Err("a file in the zip with an unsafe name".into()) };
        let name: PathBuf = p.components().skip(1).collect();
        let Some(name) = name.to_str().map(str::to_string) else { continue };
        if name.is_empty() || name.contains(['/', '\\']) { continue; }
        let mut b = vec![];
        f.read_to_end(&mut b).map_err(|e| e.to_string())?;
        files.push((name, b));
    }
    let mods = files.iter().find(|(n, _)| n.eq_ignore_ascii_case(MODS_FILE)).map(|(_, b)| String::from_utf8_lossy(b).into_owned()).unwrap_or_default();
    if !supports(&mods, &mod_version) {
        say(&format!("version {ver} does not work with mod {mod_version} (it works with: {}); this one stays", mods.lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join(", ")));
        return Ok(false);
    }

    let old_ver = mine.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(".");
    let older = here.join("older").join(&old_ver);
    std::fs::create_dir_all(&older).map_err(|e| e.to_string())?;
    let settings_there = here.join(SETTINGS).exists();
    for (name, b) in &files {
        let at = here.join(name);
        match plan(name, settings_there, &me) {
            Put::Keep => continue,
            Put::Beside => { if at.exists() { let _ = std::fs::copy(&at, older.join(name)); } write(&here.join(format!("{name}.new")), b)?; }
            Put::Myself => {
                let _ = std::fs::copy(&at, older.join(name));
                let aside = here.join(format!("{name}.old"));
                let _ = std::fs::remove_file(&aside);
                std::fs::rename(&at, &aside).map_err(|e| format!("{name}: {e}"))?;
                write(&at, b)?;
            }
            Put::Replace => { if at.exists() { std::fs::copy(&at, older.join(name)).map_err(|e| format!("{name}: {e}"))?; } write(&at, b)?; }
        }
    }
    say(&format!("now version {ver} (the old files are in older\\{old_ver}; your settings were kept)"));
    Ok(true)
}
fn write(at: &Path, b: &[u8]) -> Result<(), String> {
    let tmp = at.with_extension("part");
    std::fs::write(&tmp, b).map_err(|e| format!("{}: {e}", at.display()))?;
    let _ = std::fs::remove_file(at);
    std::fs::rename(&tmp, at).map_err(|e| format!("{}: {e}", at.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_compare_by_number_not_text() {
        assert!(newer(&version("v0.9.10").unwrap(), &version("0.9.9").unwrap()));
        assert!(newer(&version("1.0").unwrap(), &version("0.9.5").unwrap()));
        assert!(!newer(&version("0.9").unwrap(), &version("0.9.0").unwrap()));
        assert!(!newer(&version("0.9.2").unwrap(), &version("0.9.2").unwrap()));
        assert!(!newer(&version("0.9.1").unwrap(), &version("0.9.2").unwrap()));
        assert_eq!(version("beta"), None);
        assert_eq!(version(""), None);
    }
    #[test]
    fn only_a_zip_with_a_good_sha256_is_taken() {
        let good = "a".repeat(64);
        let r = serde_json::json!({ "assets": [
            { "name": "other.zip", "browser_download_url": "u0", "digest": format!("sha256:{good}") },
            { "name": "Metro-Exodus-Ultimate-0.9.3.zip", "browser_download_url": "u1", "digest": format!("sha256:{}", good.to_uppercase()) },
        ]});
        assert_eq!(pick_zip(&r, "0.9.3"), Some(("u1".into(), good.clone())));
        assert_eq!(pick_zip(&r, "0.9.4"), None);
        let no_sum = serde_json::json!({ "assets": [{ "name": "Metro-Exodus-Ultimate-0.9.3.zip", "browser_download_url": "u1" }] });
        assert_eq!(pick_zip(&no_sum, "0.9.3"), None);
        let short = serde_json::json!({ "assets": [{ "name": "Metro-Exodus-Ultimate-0.9.3.zip", "browser_download_url": "u1", "digest": "sha256:abc" }] });
        assert_eq!(pick_zip(&short, "0.9.3"), None);
    }
    #[test]
    fn the_mod_must_be_in_the_list() {
        let m = "# the versions of RippeR37's MetroExodusVR this release works with\n0.9.4\n0.9.5  # since 0.9.3\n";
        assert!(supports(m, "0.9.4"));
        assert!(supports(m, "0.9.5"));
        assert!(!supports(m, "0.9.6"));
        assert!(!supports("", "0.9.4"));
        assert!(!supports(m, "nonsense"));
    }
    #[test]
    fn the_switch_in_the_settings() {
        assert!(switched_off("auto_update = 0   # off\n"));
        assert!(!switched_off("auto_update = 1\n"));
        assert!(!switched_off("# auto_update = 0\n"));
        assert!(!switched_off("knife = 0\n"));
        assert!(!switched_off(""));
    }
    #[test]
    fn his_settings_stay_and_the_start_file_goes_beside() {
        assert_eq!(plan("MetroExodusUltimate.ini", true, "updater.exe"), Put::Keep);
        assert_eq!(plan("MetroExodusUltimate.ini", false, "updater.exe"), Put::Replace);
        assert_eq!(plan("Metro Exodus Ultimate.cmd", true, "updater.exe"), Put::Beside);
        assert_eq!(plan("MetroExodusUltimate-updater.exe", true, "MetroExodusUltimate-updater.exe"), Put::Myself);
        assert_eq!(plan("MetroExodusUltimate.dll", true, "MetroExodusUltimate-updater.exe"), Put::Replace);
    }
}
