use std::{
    env,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn resolve_gh(url: &str) -> Result<String, String> {
    let p: Vec<&str> = url.trim_end_matches('/').split('/').collect();
    if p.len() < 5 {
        return Err("Неверная ссылка GitHub".into());
    }
    let api = format!("https://api.{}.com/repos/{}/{}/releases/latest", "github", p[3], p[4]);
    println!("🔍 Ищу релиз {}/{}...", p[3], p[4]);

    let out = Command::new("curl")
        .args(["-fsSL", "-H", "User-Agent: AerOS-sulot", &api])
        .output()
        .map_err(|e| format!("Ошибка запуска curl: {}", e))?;

    if !out.status.success() {
        return Err("Не удалось получить релиз с GitHub API".into());
    }

    let body = String::from_utf8_lossy(&out.stdout);
    let mut urls = Vec::new();
    for part in body.split("\"browser_download_url\"") {
        if let Some(start) = part.find("https://") {
            if let Some(end) = part[start..].find('"') {
                let dl = &part[start..start + end];
                let low = dl.to_lowercase();
                if !low.ends_with(".sha256") && !low.ends_with(".sig") && !low.ends_with(".zsync") {
                    urls.push(dl.to_string());
                }
            }
        }
    }

    for ext in [".appimage", ".deb", "linux-amd64", "linux-x64", "x86_64"] {
        if let Some(u) = urls.iter().find(|u| u.to_lowercase().contains(ext)) {
            return Ok(u.clone());
        }
    }
    if urls.len() == 1 {
        return Ok(urls[0].clone());
    }

    Err("Не найден подходящий файл для Linux x86_64".into())
}

fn download(url: &str, dest: &Path) -> Result<(), String> {
    let status = Command::new("curl")
        .args(["-fL#", "-A", "AerOS-sulot", url, "-o"])
        .arg(dest)
        .status()
        .map_err(|e| format!("Ошибка curl: {}", e))?;

    if status.success() {
        println!("✅ Скачивание завершено!");
        Ok(())
    } else {
        Err("Не удалось скачать файл".into())
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("⚡ AerOS sulot v1.0.1 — мгновенный раннер из сети");
        eprintln!("Использование: sulot <url_или_github_repo>");
        std::process::exit(1);
    }

    let url = if args[1].contains("github.com") && !args[1].contains("/releases/download/") {
        resolve_gh(&args[1]).unwrap_or_else(|e| {
            eprintln!("❌ {}", e);
            std::process::exit(1);
        })
    } else {
        args[1].clone()
    };

    let fname = url.split('?').next().unwrap_or("app").split('/').last().unwrap_or("app");
    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    let dir = PathBuf::from(&home).join(".local/bin/sulot-apps");
    fs::create_dir_all(&dir).ok();
    let dest = dir.join(fname);

    println!("📦 {}", fname);
    if let Err(e) = download(&url, &dest) {
        eprintln!("❌ {}", e);
        std::process::exit(1);
    }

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
        fs::write(
            apps.join(format!("sulot-{}.desktop", name)),
            format!("[Desktop Entry]\nType=Application\nName={}\nExec=\"{}\"\nTerminal=false\n", name, dest.display()),
        ).ok();
        Command::new("update-desktop-database").arg(&apps).status().ok();
        Command::new(&dest).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
        println!("🚀 {} запущен и добавлен в меню!", name);
    }
}
