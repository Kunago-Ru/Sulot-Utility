use std::{env, fs::{self, File}, io::{self, Read, Write}, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::{Command, Stdio}};

fn resolve_gh(url: &str) -> Result<String, String> {
    let p: Vec<&str> = url.trim_end_matches('/').split('/').collect();
    if p.len() < 5 { return Err("Неверная ссылка GitHub".into()); }
    let api = format!("https://api.{}.com/repos/{}/{}/releases/latest", "github", p[3], p[4]);
    println!("🔍 Ищу релиз {}/{}...", p[3], p[4]);
    let j: serde_json::Value = ureq::get(&api).set("User-Agent", "AerOS-sulot").call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
    let assets = j["assets"].as_array().ok_or("Нет файлов в релизе")?;
    for ext in [".appimage", ".deb", "linux-amd64", "linux-x64", "x86_64"] {
        for a in assets {
            if let (Some(n), Some(u)) = (a["name"].as_str(), a["browser_download_url"].as_str()) {
                let l = n.to_lowercase();
                if l.contains(ext) && !l.ends_with(".sha256") && !l.ends_with(".sig") { return Ok(u.into()); }
            }
        }
    }
    Err("Не найден бинарник под Linux x86_64".into())
}

fn download(url: &str, dest: &Path) -> Result<(), String> {
    let resp = ureq::get(url).set("User-Agent", "AerOS-sulot").call().map_err(|e| e.to_string())?;
    let total: u64 = resp.header("Content-Length").and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut r = resp.into_reader();
    let mut f = File::create(dest).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 32768];
    let mut dl: u64 = 0;
    loop {
        let n = r.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        dl += n as u64;
        if total > 0 { print!("\r⬇️  {}% ({:.1}/{:.1} МБ)", dl * 100 / total, dl as f64 / 1048576.0, total as f64 / 1048576.0); }
        else { print!("\r⬇️  {:.1} МБ", dl as f64 / 1048576.0); }
        io::stdout().flush().ok();
    }
    println!("\n✅ Готово!");
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 { eprintln!("Использование: sulot <url_или_github_repo>"); std::process::exit(1); }
    let url = if args[1].contains("github.com") && !args[1].contains("/releases/download/") {
        resolve_gh(&args[1]).unwrap_or_else(|e| { eprintln!("❌ {}", e); std::process::exit(1); })
    } else { args[1].clone() };

    let fname = url.split('?').next().unwrap_or("app").split('/').last().unwrap_or("app");
    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    let dir = PathBuf::from(&home).join(".local/bin/sulot-apps");
    fs::create_dir_all(&dir).ok();
    let dest = dir.join(fname);

    println!("📦 {}", fname);
    if let Err(e) = download(&url, &dest) { eprintln!("❌ {}", e); std::process::exit(1); }

    if fname.to_lowercase().ends_with(".deb") {
        Command::new("sudo").args(["apt", "install", "-y"]).arg(&dest).status().ok();
        fs::remove_file(&dest).ok();
    } else {
        let mut p = fs::metadata(&dest).unwrap().permissions();
        p.set_mode(0o755);
        fs::set_permissions(&dest, p).ok();
        let name = fname.split('.').next().unwrap_or(fname);
        let apps = PathBuf::from(&home).join(".local/share/applications");
        fs::create_dir_all(&apps).ok();
        fs::write(apps.join(format!("sulot-{}.desktop", name)), format!("[Desktop Entry]\nType=Application\nName={}\nExec=\"{}\"\nTerminal=false\n", name, dest.display())).ok();
        Command::new("update-desktop-database").arg(&apps).status().ok();
        Command::new(&dest).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
        println!("🚀 {} запущен и добавлен в меню!", name);
    }
}
