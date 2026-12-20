use std::{fs, path::Path};
use vjay_application::ports::PortResult;
pub(super) const LIMIT: u64 = 6 * 1024 * 1024 * 1024;
const RESERVE: u64 = 512 * 1024 * 1024;
pub(crate) fn available(root: &Path) -> PortResult<u64> {
    free_bytes(root)
        .map_err(|e| format!("Cannot check video cache space at {}: {e}", root.display()))
}

#[cfg(windows)]
fn free_bytes(root: &Path) -> windows::core::Result<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{Win32::Storage::FileSystem::GetDiskFreeSpaceExW, core::PCWSTR};

    let directory: Vec<u16> = root.as_os_str().encode_wide().chain([0]).collect();
    let mut bytes = 0;
    // SAFETY: The terminated UTF-16 path and output live through the call.
    // Request the caller's allowance so volume quotas are respected.
    unsafe {
        GetDiskFreeSpaceExW(PCWSTR(directory.as_ptr()), Some(&mut bytes), None, None)?;
    }
    Ok(bytes)
}

#[cfg(unix)]
fn free_bytes(root: &Path) -> std::io::Result<u64> {
    use std::{ffi::CString, mem::MaybeUninit, os::unix::ffi::OsStrExt};

    let directory = CString::new(root.as_os_str().as_bytes())?;
    let mut stats = MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: statvfs initializes the output on success. The path is NUL-terminated.
    let stats = unsafe {
        if libc::statvfs(directory.as_ptr(), stats.as_mut_ptr()) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        stats.assume_init()
    };
    let bytes = u128::from(stats.f_bavail) * u128::from(stats.f_frsize);
    Ok(u64::try_from(bytes).unwrap_or(u64::MAX))
}

pub(super) fn check(root: &Path, partial: Option<&Path>) -> PortResult<()> {
    if available(root)? < RESERVE {
        return Err("GPU video cache needs more free disk space".into());
    }
    if partial
        .and_then(|p| fs::metadata(p).ok())
        .is_some_and(|m| m.len() > LIMIT)
    {
        return Err("GPU video cache exceeds the 6 GiB per-clip limit".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_cache_directory_without_external_tools() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path().join("動画 cache");
        let error = available(&cache).unwrap_err();
        assert!(error.contains("動画 cache"));
        fs::create_dir(&cache).unwrap();
        available(&cache).unwrap();
    }
}
