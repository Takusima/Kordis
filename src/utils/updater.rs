use std::path::PathBuf;
use tokio::sync::mpsc;
use log::info;
use serde::{Deserialize, Serialize};

const REPO_OWNER: &str = "Takusima";
/// The experimental macOS build in each release (Apple Silicon).
const MACOS_ASSET: &str = "Kordis-macOS-arm64-experimental.zip";
const REPO_NAME: &str = "Kordis";
const CONFIG_FILE: &str = ".litecord_updater_config.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: String,
    pub download_url: String,
    pub release_name: String,
    pub release_body: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct UpdaterConfig {
    ignored_version: Option<String>,
}

fn get_config_path() -> PathBuf {
    PathBuf::from(CONFIG_FILE)
}

pub fn is_version_ignored(tag: &str) -> bool {
    let path = get_config_path();
    if path.exists() {
        if let Ok(data) = std::fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<UpdaterConfig>(&data) {
                if let Some(ref ignored) = cfg.ignored_version {
                    return ignored == tag;
                }
            }
        }
    }
    false
}

pub fn save_ignored_version(tag: &str) {
    let cfg = UpdaterConfig {
        ignored_version: Some(tag.to_string()),
    };
    if let Ok(data) = serde_json::to_string_pretty(&cfg) {
        let _ = std::fs::write(get_config_path(), data);
        info!("🏷️ Versão {} marcada como ignorada em {}", tag, CONFIG_FILE);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedVersionInfo {
    pub status: VersionComparisonStatus,
    pub local_version: String,
    pub local_hash: String,
    pub is_dirty: bool,
    pub remote_version: String,
    pub remote_tag: String,
    pub release_name: String,
    pub release_body: String,
    pub download_url: String,
    pub formatted_status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VersionComparisonStatus {
    UpToDate,        // Atualizado
    Outdated,        // Desatualizado
    AheadOfRelease,  // Dev / À frente da release pública
    Modified,        // Modificado localmente (dirty)
}

/// Returns the formatted local version string (e.g. "v0.3.8 (0a21d14)" or "v0.3.8 (0a21d14-modified)")
pub fn get_local_version_string() -> String {
    let base_ver = env!("CARGO_PKG_VERSION");
    let git_hash = env!("KORDIS_GIT_HASH");
    let is_dirty = env!("KORDIS_GIT_DIRTY") == "true";

    if is_dirty {
        format!("v{} ({}-modified)", base_ver, git_hash)
    } else {
        format!("v{} ({})", base_ver, git_hash)
    }
}

/// Compares semantic versions, including prerelease precedence.
/// A stable release is newer than a prerelease with the same numeric version.
fn compare_prerelease(remote: &str, current: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;

    let remote_ids: Vec<&str> = remote.split('.').collect();
    let current_ids: Vec<&str> = current.split('.').collect();

    for (remote_id, current_id) in remote_ids.iter().zip(current_ids.iter()) {
        let ordering = match (remote_id.parse::<u64>(), current_id.parse::<u64>()) {
            (Ok(r), Ok(c)) => r.cmp(&c),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => remote_id.cmp(current_id),
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }

    remote_ids.len().cmp(&current_ids.len())
}

pub fn is_newer_version(remote_ver: &str, current_ver: &str) -> bool {
    fn parse_version(value: &str) -> (Vec<u64>, Option<&str>) {
        let without_build = value.trim().trim_start_matches('v').split('+').next().unwrap_or("");
        let (core, prerelease) = without_build.split_once('-').unwrap_or((without_build, ""));
        let numbers = core.split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect();
        (numbers, (!prerelease.is_empty()).then_some(prerelease))
    }

    let (remote_numbers, remote_prerelease) = parse_version(remote_ver);
    let (current_numbers, current_prerelease) = parse_version(current_ver);

    for index in 0..remote_numbers.len().max(current_numbers.len()) {
        let remote = remote_numbers.get(index).copied().unwrap_or(0);
        let current = current_numbers.get(index).copied().unwrap_or(0);
        if remote != current {
            return remote > current;
        }
    }

    match (remote_prerelease, current_prerelease) {
        (None, Some(_)) => true,
        (Some(_), None) => false,
        (Some(remote), Some(current)) => compare_prerelease(remote, current).is_gt(),
        (None, None) => false,
    }
}

/// Checks GitHub API for the latest release (respecting ignored versions)
pub async fn check_for_updates() -> Option<ReleaseInfo> {
    let det = check_version_status_detailed(true).await.ok()?;
    if det.status == VersionComparisonStatus::Outdated && !is_version_ignored(&det.remote_tag) {
        Some(ReleaseInfo {
            tag_name: det.remote_tag,
            version: det.remote_version,
            download_url: det.download_url,
            release_name: det.release_name,
            release_body: det.release_body,
        })
    } else {
        None
    }
}

/// Manually checks GitHub API for the latest release and returns complete comparison status
pub async fn check_for_updates_manual() -> Result<DetailedVersionInfo, String> {
    check_version_status_detailed(false).await
}

pub async fn check_version_status_detailed(respect_ignored: bool) -> Result<DetailedVersionInfo, String> {
    let local_version = env!("CARGO_PKG_VERSION").to_string();
    let local_hash = env!("KORDIS_GIT_HASH").to_string();
    let is_dirty = env!("KORDIS_GIT_DIRTY") == "true";

    let url = format!("https://api.github.com/repos/{}/{}/releases/latest", REPO_OWNER, REPO_NAME);
    info!("🔍 Comparando versão local ({}) com a última release do GitHub...", get_local_version_string());

    let client = reqwest::Client::builder()
        .user_agent("Kordis-App-Updater")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Erro ao inicializar cliente HTTP: {:?}", e))?;

    let resp = client.get(&url).send().await
        .map_err(|e| format!("Falha de conexão com o GitHub: {:?}", e))?;

    if !resp.status().is_success() {
        if resp.status().as_u16() == 404 {
            return Err(
                "No public Kordis release is available yet. Branch builds are stored as GitHub Actions artifacts and cannot be installed by the in-app updater. Publish a tagged release with Kordis-Setup-x64.exe to enable automatic updates.".to_string()
            );
        }
        return Err(format!("API do GitHub retornou status HTTP {}", resp.status()));
    }

    let json: serde_json::Value = resp.json().await
        .map_err(|e| format!("Erro ao decodificar JSON do GitHub: {:?}", e))?;

    let tag_name = json["tag_name"].as_str().unwrap_or("v0.0.0").to_string();
    let remote_version = tag_name.trim_start_matches('v').to_string();

    let target_asset_name = if cfg!(target_os = "windows") {
        "Kordis-Setup-x64.exe"
    } else if cfg!(target_os = "macos") {
        MACOS_ASSET
    } else {
        "kordis-linux-x64.tar.gz"
    };

    let mut download_url = String::new();
    if let Some(assets) = json["assets"].as_array() {
        for asset in assets {
            if let Some(name) = asset["name"].as_str() {
                if name == target_asset_name {
                    if let Some(durl) = asset["browser_download_url"].as_str() {
                        download_url = durl.to_string();
                        break;
                    }
                }
            }
        }
    }

    if download_url.is_empty() {
        download_url = format!(
            "https://github.com/{}/{}/releases/download/{}/{}",
            REPO_OWNER, REPO_NAME, tag_name, target_asset_name
        );
    }

    if respect_ignored && is_version_ignored(&tag_name) {
        info!("Versão remota {} está marcada como ignorada pelo usuário.", tag_name);
    }

    let (r, h, l) = (&remote_version, &local_hash, &local_version);
    let (status, formatted_status) = if is_newer_version(&remote_version, &local_version) {
        (
            VersionComparisonStatus::Outdated,
            crate::utils::i18n_ui::pick([
                format!("Outdated (v{} available on GitHub)", r),
                format!("Desatualizado (v{} disponível no GitHub)", r),
                format!("Desactualizado (v{} disponible en GitHub)", r),
                format!("Veraltet (v{} auf GitHub verfügbar)", r),
                format!("Obsolète (v{} disponible sur GitHub)", r),
                format!("Устарело (v{} доступна на GitHub)", r),
                format!("古いバージョン（GitHubでv{}が公開中）", r),
            ]),
        )
    } else if is_newer_version(&local_version, &remote_version) {
        if is_dirty {
            (
                VersionComparisonStatus::Modified,
                crate::utils::i18n_ui::pick([
                    format!("Dev / Modified ({}-modified • release v{})", h, r),
                    format!("Dev / Modificado ({}-modified • release v{})", h, r),
                    format!("Dev / Modificado ({}-modified • versión v{})", h, r),
                    format!("Dev / Geändert ({}-modified • Release v{})", h, r),
                    format!("Dev / Modifié ({}-modified • version v{})", h, r),
                    format!("Dev / Изменено ({}-modified • релиз v{})", h, r),
                    format!("Dev / 変更あり（{}-modified • リリース v{}）", h, r),
                ]),
            )
        } else {
            (
                VersionComparisonStatus::AheadOfRelease,
                crate::utils::i18n_ui::pick([
                    format!("Up to date / Dev ({} • ahead of release v{})", h, r),
                    format!("Atualizado / Dev ({} • à frente da release v{})", h, r),
                    format!("Actualizado / Dev ({} • por delante de la versión v{})", h, r),
                    format!("Aktuell / Dev ({} • neuer als Release v{})", h, r),
                    format!("À jour / Dev ({} • en avance sur la version v{})", h, r),
                    format!("Актуально / Dev ({} • новее релиза v{})", h, r),
                    format!("最新 / Dev（{} • リリース v{} より新しい）", h, r),
                ]),
            )
        }
    } else {
        if is_dirty {
            (
                VersionComparisonStatus::Modified,
                crate::utils::i18n_ui::pick([
                    format!("Modified ({}-modified • base v{})", h, r),
                    format!("Modificado ({}-modified • base v{})", h, r),
                    format!("Modificado ({}-modified • base v{})", h, r),
                    format!("Geändert ({}-modified • Basis v{})", h, r),
                    format!("Modifié ({}-modified • base v{})", h, r),
                    format!("Изменено ({}-modified • основа v{})", h, r),
                    format!("変更あり（{}-modified • ベース v{}）", h, r),
                ]),
            )
        } else {
            (
                VersionComparisonStatus::UpToDate,
                crate::utils::i18n_ui::pick([
                    format!("Up to date (v{} • {})", l, h),
                    format!("Atualizado (v{} • {})", l, h),
                    format!("Actualizado (v{} • {})", l, h),
                    format!("Aktuell (v{} • {})", l, h),
                    format!("À jour (v{} • {})", l, h),
                    format!("Актуально (v{} • {})", l, h),
                    format!("最新（v{} • {}）", l, h),
                ]),
            )
        }
    };

    info!("📊 Status de Versionamento: {}", formatted_status);

    Ok(DetailedVersionInfo {
        status,
        local_version,
        local_hash,
        is_dirty,
        remote_version,
        remote_tag: tag_name.clone(),
        release_name: json["name"].as_str().unwrap_or(&tag_name).to_string(),
        release_body: json["body"].as_str().unwrap_or("").to_string(),
        download_url,
        formatted_status,
    })
}

fn get_secure_update_dir() -> PathBuf {
    #[cfg(unix)]
    {
        if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
            let path = PathBuf::from(runtime_dir).join("kordis_update");
            let _ = std::fs::create_dir_all(&path);
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700));
            return path;
        }
        if let Ok(home) = std::env::var("HOME") {
            let path = PathBuf::from(home).join(".cache").join("kordis").join("update");
            let _ = std::fs::create_dir_all(&path);
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700));
            return path;
        }
    }
    std::env::temp_dir()
}

/// Downloads the release file and launches the updater/installer
#[cfg_attr(target_os = "macos", allow(unreachable_code))]
pub async fn download_and_install_update(
    download_url: String,
    progress_tx: mpsc::Sender<f32>,
) -> Result<(), String> {
    // macOS (experimental): no in-place install yet; the new .app is downloaded by
    // the browser from the release page instead of replacing this one.
    #[cfg(target_os = "macos")]
    {
        let _ = progress_tx;
        let page = format!("https://github.com/{}/{}/releases/latest", REPO_OWNER, REPO_NAME);
        info!("Atualização no macOS: abrindo {} ({})", page, download_url);
        return std::process::Command::new("open").arg(page).spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    info!("Iniciando download da atualização: {}", download_url);
    if !download_url.starts_with("https://github.com/Takusima/Kordis/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
        && !download_url.starts_with("https://github-releases.githubusercontent.com/")
    {
        return Err("URL de atualização rejeitada por segurança: domínio não oficial.".to_string());
    }

    let client = reqwest::Client::builder()
        .user_agent("Kordis-App-Updater")
        .build()
        .map_err(|e| format!("Erro ao criar cliente HTTP: {:?}", e))?;

    let mut response = client.get(&download_url).send().await
        .map_err(|e| format!("Falha na conexão de download: {:?}", e))?;

    if !response.status().is_success() {
        return Err(format!("Download falhou com status HTTP {}", response.status()));
    }

    let total_size = response.content_length().unwrap_or(0);
    let temp_dir = get_secure_update_dir();

    if cfg!(target_os = "windows") {
        let installer_path = temp_dir.join("Kordis-Update-Setup.exe");
        let mut file = tokio::fs::File::create(&installer_path).await
            .map_err(|e| format!("Falha ao criar arquivo temporário: {:?}", e))?;

        let mut downloaded: u64 = 0;

        while let Some(chunk) = response.chunk().await.map_err(|e| format!("Erro no download: {:?}", e))? {
            tokio::io::AsyncWriteExt::write_all(&mut file, &chunk).await
                .map_err(|e| format!("Erro ao gravar dados: {:?}", e))?;

            downloaded += chunk.len() as u64;
            if total_size > 0 {
                let progress = (downloaded as f32 / total_size as f32).clamp(0.0, 1.0);
                let _ = progress_tx.try_send(progress);
            }
        }

        tokio::io::AsyncWriteExt::flush(&mut file).await
            .map_err(|e| format!("Erro no flush do arquivo: {:?}", e))?;
        drop(file);

        if total_size > 0 && downloaded != total_size {
            let _ = tokio::fs::remove_file(&installer_path).await;
            return Err(format!("Download incompleto (recebidos {} de {} bytes). O instalador não foi executado.", downloaded, total_size));
        }
        if downloaded < 500_000 {
            let _ = tokio::fs::remove_file(&installer_path).await;
            return Err(format!("Download truncado ou corrompido (apenas {} bytes recebidos).", downloaded));
        }

        let _ = progress_tx.try_send(1.0);
        info!("Download concluído e validado ({} bytes)! Executando instalador: {:?}", downloaded, installer_path);

        // Run installer and terminate current application cleanly
        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            let installer_str = installer_path.to_string_lossy().to_string();

            // Run detached via cmd with a 1-second delay so this process terminates and unlocks all files
            let res = Command::new("cmd")
                .args([
                    "/c",
                    "timeout",
                    "/t",
                    "1",
                    "/nobreak",
                    ">nul",
                    "&",
                    "start",
                    "",
                    &installer_str,
                    "/SP-",
                    "/SILENT",
                    "/FORCECLOSEAPPLICATIONS",
                    "/RESTARTAPPLICATIONS",
                ])
                .spawn();

            match res {
                Ok(_) => {
                    info!("Instalador agendado com sucesso. Encerrando processo do Kordis para atualização...");
                    unsafe {
                        windows_sys::Win32::System::Threading::TerminateProcess(
                            windows_sys::Win32::System::Threading::GetCurrentProcess(),
                            0,
                        );
                    }
                    std::process::exit(0);
                }
                Err(_e) => {
                    // Fallback direct spawn
                    let _ = Command::new(&installer_path)
                        .args(["/SP-", "/FORCECLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"])
                        .spawn();
                    std::process::exit(0);
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(())
        }
    } else {
        // Linux: Download .tar.gz and extract binary to ~/.local/bin/kordis
        let tar_path = temp_dir.join("kordis-update.tar.gz");
        let mut file = tokio::fs::File::create(&tar_path).await
            .map_err(|e| format!("Falha ao criar arquivo temporário: {:?}", e))?;

        let mut downloaded: u64 = 0;

        while let Some(chunk) = response.chunk().await.map_err(|e| format!("Erro no download: {:?}", e))? {
            tokio::io::AsyncWriteExt::write_all(&mut file, &chunk).await
                .map_err(|e| format!("Erro ao gravar dados: {:?}", e))?;

            downloaded += chunk.len() as u64;
            if total_size > 0 {
                let progress = (downloaded as f32 / total_size as f32).clamp(0.0, 1.0);
                let _ = progress_tx.try_send(progress);
            }
        }

        tokio::io::AsyncWriteExt::flush(&mut file).await
            .map_err(|e| format!("Erro no flush do arquivo: {:?}", e))?;
        drop(file);

        if total_size > 0 && downloaded != total_size {
            let _ = tokio::fs::remove_file(&tar_path).await;
            return Err(format!("Download incompleto (recebidos {} de {} bytes). A extração foi cancelada.", downloaded, total_size));
        }
        if downloaded < 500_000 {
            let _ = tokio::fs::remove_file(&tar_path).await;
            return Err(format!("Download truncado ou corrompido (apenas {} bytes recebidos).", downloaded));
        }

        let _ = progress_tx.try_send(1.0);
        info!("Download concluído e validado ({} bytes)! Atualizando binário Linux...", downloaded);

        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let install_bin_dir = PathBuf::from(&home).join(".local/bin");
        let _ = std::fs::create_dir_all(&install_bin_dir);

        // Extract tar.gz in temp directory
        let extract_dir = temp_dir.join("kordis_extracted");
        let _ = std::fs::remove_dir_all(&extract_dir);
        let _ = std::fs::create_dir_all(&extract_dir);

        let Some(tar_path_str) = tar_path.to_str() else {
            let _ = std::fs::remove_file(&tar_path);
            let _ = std::fs::remove_dir_all(&extract_dir);
            return Err("Caminho do arquivo de atualização contém caracteres inválidos.".to_string());
        };
        let Some(extract_dir_str) = extract_dir.to_str() else {
            let _ = std::fs::remove_file(&tar_path);
            let _ = std::fs::remove_dir_all(&extract_dir);
            return Err("Diretório temporário de atualização inválido.".to_string());
        };
        let extract_res = std::process::Command::new("tar")
            .args(["-xzf", tar_path_str, "-C", extract_dir_str])
            .status();

        if let Ok(status) = extract_res {
            if status.success() {
                let new_bin = extract_dir.join("kordis");
                let target_bin = install_bin_dir.join("kordis");
                if new_bin.exists() {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(&new_bin, std::fs::Permissions::from_mode(0o755));
                    }

                    // On Linux/Unix, replacing a running binary in-place with fs::copy fails with ETXTBSY (Text file busy).
                    // We write to a temporary file in the same directory and use atomic rename (or remove_file + copy).
                    let temp_target = install_bin_dir.join(format!(".kordis_update_{}", std::process::id()));
                    let mut updated = false;
                    if let Ok(_) = std::fs::copy(&new_bin, &temp_target) {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            let _ = std::fs::set_permissions(&temp_target, std::fs::Permissions::from_mode(0o755));
                        }
                        if std::fs::rename(&temp_target, &target_bin).is_ok() {
                            updated = true;
                        }
                    }

                    if !updated {
                        let _ = std::fs::remove_file(&temp_target);
                        let _ = std::fs::remove_file(&tar_path);
                        let _ = std::fs::remove_dir_all(&extract_dir);
                        return Err(format!(
                            "Não foi possível substituir o binário em {:?}; a instalação atual foi preservada.",
                            target_bin
                        ));
                    }

                    // Update the currently running executable location only when it is writable.
                    // If the app runs from a protected path (for example /usr/bin), leave it
                    // untouched and launch the fresh user-local copy instead.
                    let mut bin_to_spawn = target_bin.clone();
                    if let Ok(curr_exe) = std::env::current_exe() {
                        if curr_exe.exists() && curr_exe != target_bin {
                            if let Some(parent) = curr_exe.parent() {
                                let curr_temp = parent.join(format!(".kordis_currexe_update_{}", std::process::id()));
                                if std::fs::copy(&new_bin, &curr_temp).is_ok() {
                                    #[cfg(unix)]
                                    {
                                        use std::os::unix::fs::PermissionsExt;
                                        let _ = std::fs::set_permissions(&curr_temp, std::fs::Permissions::from_mode(0o755));
                                    }
                                    if std::fs::rename(&curr_temp, &curr_exe).is_ok() {
                                        bin_to_spawn = curr_exe;
                                    } else {
                                        let _ = std::fs::remove_file(&curr_temp);
                                    }
                                }
                            }
                        }
                    }
                    if !bin_to_spawn.exists() {
                        let _ = std::fs::remove_file(&tar_path);
                        let _ = std::fs::remove_dir_all(&extract_dir);
                        return Err("A atualização foi extraída, mas nenhum executável de destino está disponível.".to_string());
                    }

                    // Update desktop icon if packaged in archive
                    let new_icon = extract_dir.join("assets/app_icon.png");
                    if new_icon.exists() {
                        let icon_512 = PathBuf::from(&home).join(".local/share/icons/hicolor/512x512/apps/kordis.png");
                        let icon_256 = PathBuf::from(&home).join(".local/share/icons/hicolor/256x256/apps/kordis.png");
                        let icon_pix = PathBuf::from(&home).join(".local/share/pixmaps/kordis.png");
                        let _ = std::fs::create_dir_all(icon_512.parent().unwrap());
                        let _ = std::fs::create_dir_all(icon_256.parent().unwrap());
                        let _ = std::fs::create_dir_all(icon_pix.parent().unwrap());
                        let _ = std::fs::copy(&new_icon, &icon_512);
                        let _ = std::fs::copy(&new_icon, &icon_256);
                        let _ = std::fs::copy(&new_icon, &icon_pix);
                    }

                    match std::process::Command::new(&bin_to_spawn).spawn() {
                        Ok(_) => {
                            info!("✅ Kordis atualizado com sucesso em {:?}! Reiniciando...", bin_to_spawn);
                            std::process::exit(0);
                        }
                        Err(error) => {
                            let _ = std::fs::remove_file(&tar_path);
                            let _ = std::fs::remove_dir_all(&extract_dir);
                            return Err(format!("A atualização foi instalada, mas não foi possível reiniciar Kordis: {error}"));
                        }
                    }
                }
            }
        }
        Err("Falha ao descompactar e instalar a atualização no Linux.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::is_newer_version;

    #[test]
    fn a_new_last_number_with_a_suffix_is_newer() {
        assert!(is_newer_version("1.3.1-beta", "1.3.0-beta"));
        assert!(is_newer_version("v1.3.1-beta", "1.3.0-beta"));
        assert!(is_newer_version("1.4.0-beta", "1.3.1-beta"));
        assert!(!is_newer_version("1.3.1-beta", "1.3.1-beta"));
        assert!(!is_newer_version("1.3.0-beta", "1.3.1-beta"));
    }

    #[test]
    fn stable_release_is_newer_than_same_prerelease_version() {
        assert!(is_newer_version("1.4.0", "1.4.0-beta"));
        assert!(is_newer_version("v1.4.0", "1.4.0-rc.2"));
        assert!(!is_newer_version("1.4.0-beta", "1.4.0"));
    }

    #[test]
    fn prerelease_identifiers_follow_semver_ordering() {
        assert!(is_newer_version("1.4.0-rc.1", "1.4.0-beta.9"));
        assert!(is_newer_version("1.4.0-beta.11", "1.4.0-beta.2"));
        assert!(!is_newer_version("1.4.0-beta.2", "1.4.0-beta.11"));
        assert!(!is_newer_version("1.4.0-alpha", "1.4.0-beta"));
    }

    #[test]
    fn build_metadata_does_not_change_version_precedence() {
        assert!(!is_newer_version("1.4.0+build.8", "1.4.0+build.1"));
        assert!(is_newer_version("1.4.1+build.1", "1.4.0+build.9"));
    }
}
