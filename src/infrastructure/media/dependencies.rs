use std::{
    env,
    path::{Path, PathBuf},
};
use vjay_application::dependencies::{DependencyResolver, DependencySettings, Report, TOOLS, Tool};

pub struct MediaTools {
    pub project: PathBuf,
    pub overrides: [Option<PathBuf>; 4],
}

fn executable(path: &Path) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(windows)]
    {
        path.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    }
}

fn on_path(binary: &Path) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .filter(|p| p.is_absolute())
        .map(|dir| dir.join(binary))
        .find(|p| executable(p))
}

impl MediaTools {
    fn lookup(&self, name: &str, auto: bool, explicit: Option<&Path>) -> PathBuf {
        let binary = PathBuf::from(format!("{name}{}", env::consts::EXE_SUFFIX));
        if let Some(path) = explicit {
            if path.is_dir() {
                return path.join(binary);
            }
            if path.components().count() == 1 {
                let file = if path.extension().is_none() {
                    path.with_extension(env::consts::EXE_EXTENSION)
                } else {
                    path.to_owned()
                };
                if let Some(found) = on_path(&file) {
                    return found;
                }
            }
            return path.to_owned();
        }
        if auto {
            #[cfg(windows)]
            {
                let file = super::windows_tools::find(name, Some(&self.project));
                if file.is_absolute() {
                    return file;
                }
            }
            #[cfg(not(windows))]
            if name == "yt-dlp" {
                let local = super::web_media::default_executable(&self.project);
                if executable(&local) {
                    return local;
                }
            }
        }
        if let Some(file) = on_path(&binary) {
            return file;
        }
        if auto {
            #[cfg(windows)]
            if name == "node"
                && let Some(p) = env::var_os("ProgramFiles")
            {
                let file = PathBuf::from(p).join("nodejs").join(&binary);
                if executable(&file) {
                    return file;
                }
            }
            #[cfg(not(windows))]
            for dir in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
                let file = Path::new(dir).join(&binary);
                if executable(&file) {
                    return file;
                }
            }
            if name == "deno"
                && let Some(home) = env::home_dir()
            {
                let file = home.join(".deno/bin").join(&binary);
                if executable(&file) {
                    return file;
                }
            }
        }
        binary
    }
}

impl DependencyResolver for MediaTools {
    fn resolve(&self, s: &DependencySettings) -> Report {
        std::array::from_fn(|i| {
            let cli = self.overrides[i].as_deref();
            let typed = s.paths[i].trim().trim_matches('"');
            let explicit = cli.or_else(|| (!typed.is_empty()).then(|| Path::new(typed)));
            let js = TOOLS[i].0 == "javascript";
            let mut path = self.lookup(if js { "deno" } else { TOOLS[i].0 }, s.automatic, explicit);
            if js && !executable(&path) && explicit.is_none_or(Path::is_dir) {
                path = self.lookup("node", s.automatic, explicit);
            }
            let found = executable(&path)
                && (!js
                    || path.file_stem().is_some_and(|stem| {
                        stem.eq_ignore_ascii_case("node") || stem.eq_ignore_ascii_case("deno")
                    }));
            Tool {
                path,
                found,
                from_cli: cli.is_some(),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overrides_win_and_invalid_manual_paths_do_not_silently_fall_back() {
        let dir = tempfile::tempdir().unwrap();
        let tools = MediaTools {
            project: dir.path().into(),
            overrides: [Some(env::current_exe().unwrap()), None, None, None],
        };
        let mut settings = DependencySettings::default();
        assert!(settings.automatic);
        settings.paths[0] = "missing".into();
        settings.paths[1] = dir.path().join("no such file").display().to_string();
        settings.paths[2] = dir.path().display().to_string();
        settings.paths[3] = env::current_exe().unwrap().display().to_string();
        let report = tools.resolve(&settings);
        assert!(report[0].found && report[0].from_cli);
        assert!(!report[1].found);
        assert_eq!(
            report[2].path,
            dir.path()
                .join(format!("yt-dlp{}", env::consts::EXE_SUFFIX))
        );
        assert!(!report[3].found);
    }
}
