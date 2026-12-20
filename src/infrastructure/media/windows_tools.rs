//! Resolve Windows media tools without relying on Explorer having refreshed PATH.
#[cfg(windows)]
use std::env;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(windows)]
pub(super) fn find(name: &str, project: Option<&Path>) -> PathBuf {
    let app = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_owned));
    let path = env::var_os("PATH").unwrap_or_default();
    let roots = ["LOCALAPPDATA", "ProgramFiles", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(|key| {
            let root = PathBuf::from(env::var_os(key)?);
            root.is_absolute().then(|| {
                root.join(if key == "LOCALAPPDATA" {
                    "Microsoft/WinGet"
                } else {
                    "WinGet"
                })
            })
        });
    resolve(
        name,
        app.as_deref(),
        project,
        env::split_paths(&path),
        roots,
    )
    .unwrap_or_else(|| format!("{name}.exe").into())
}

fn resolve(
    name: &str,
    app: Option<&Path>,
    project: Option<&Path>,
    path: impl Iterator<Item = PathBuf>,
    roots: impl Iterator<Item = PathBuf>,
) -> Option<PathBuf> {
    let exe = format!("{name}.exe");
    let downloader = name == "yt-dlp";
    if downloader {
        // A release archive can move. Never probe a CI checkout on the user's machine.
        let checkout =
            project.filter(|root| app.is_some_and(|dir| dir.starts_with(root.join("target"))));
        if let Some(file) = checkout
            .into_iter()
            .chain(app)
            .map(|root| root.join(".venv-web/Scripts").join(&exe))
            .find(|p| p.is_file())
        {
            return Some(file);
        }
    }
    if let Some(file) = app
        .into_iter()
        .map(Path::to_owned)
        .chain(path.filter(|p| p.is_absolute()))
        .map(|dir| dir.join(&exe))
        .find(|p| p.is_file())
    {
        return Some(file);
    }
    for root in roots {
        let link = root.join("Links").join(&exe);
        if link.is_file() {
            return Some(link);
        }
        // Portable packages can be installed without a working Links alias.
        let packages = root.join("Packages");
        let Ok(entries) = fs::read_dir(packages) else {
            continue;
        };
        for entry in entries.flatten() {
            let folder = entry.file_name();
            let id = folder.to_string_lossy();
            let id = id.split('_').next().unwrap_or_default();
            let dir = entry.path();
            if (downloader && id.eq_ignore_ascii_case("yt-dlp.yt-dlp"))
                || (name == "deno" && id.eq_ignore_ascii_case("DenoLand.Deno"))
            {
                let file = dir.join(&exe);
                if file.is_file() {
                    return Some(file);
                }
            } else if matches!(name, "ffmpeg" | "ffprobe")
                && ["Gyan.FFmpeg", "Gyan.FFmpeg.Essentials", "BtbN.FFmpeg"]
                    .iter()
                    .any(|s| id.eq_ignore_ascii_case(s))
            {
                // WinGet FFmpeg archives usually contain one versioned directory.
                let children = fs::read_dir(&dir)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path());
                if let Some(file) = std::iter::once(dir)
                    .chain(children)
                    .map(|base| base.join("bin").join(&exe))
                    .find(|p| p.is_file())
                {
                    return Some(file);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn install(path: PathBuf) -> PathBuf {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, []).unwrap();
        path
    }

    #[test]
    fn release_finds_winget_even_without_path_or_links() {
        let tmp = tempfile::tempdir().unwrap();
        let app = tmp.path().join("VJAY Release");
        let checkout = tmp.path().join("CI");
        let venv = install(checkout.join(".venv-web/Scripts/yt-dlp.exe"));
        let user = tmp.path().join("ユーザー/Microsoft/WinGet");
        let machine = tmp.path().join("Program Files/WinGet");
        let lookup = |dir: &Path| {
            resolve(
                "yt-dlp",
                Some(dir),
                Some(&checkout),
                std::iter::empty(),
                [user.clone(), machine.clone()].into_iter(),
            )
        };
        assert_eq!(lookup(&checkout.join("target/release")), Some(venv));
        install(user.join("Packages/yt-dlp.yt-dlp-extra_WinGet/yt-dlp.exe"));
        assert_eq!(lookup(&app), None);
        let portable = install(
            machine.join("Packages/yt-dlp.yt-dlp_Microsoft.Winget.Source_8wekyb3d8bbwe/yt-dlp.exe"),
        );
        assert_eq!(lookup(&app), Some(portable));
        let alias = install(user.join("Links/yt-dlp.exe"));
        assert_eq!(lookup(&app), Some(alias));
        let local = install(app.join("yt-dlp.exe"));
        assert_eq!(lookup(&app), Some(local));
    }

    #[test]
    fn path_precedes_win_get_and_ffmpeg_archives_have_nested_bins() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("WinGet");
        let bin = root.join("Packages/Gyan.FFmpeg_WinGet/ffmpeg-8-full_build/bin");
        for tool in ["ffmpeg", "ffprobe"] {
            let name = format!("{tool}.exe");
            let installed = install(bin.join(&name));
            let lookup = |path: Vec<PathBuf>| {
                resolve(
                    tool,
                    None,
                    None,
                    path.into_iter(),
                    std::iter::once(root.clone()),
                )
            };
            assert_eq!(lookup(vec![]), Some(installed));
            let custom = tmp.path().join("custom tools");
            let local = install(custom.join(&name));
            assert_eq!(lookup(vec![custom]), Some(local));
        }
    }
}
