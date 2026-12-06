//! Package management operations
//!
//! Handles package installation, building, and dependency resolution

use anyhow::Result;
use colored::Colorize;
use std::path::Path;
use std::process::Command;

/// Base URL for cloning AUR package git repos.
/// Override with `SIGMAOS_AUR_GIT` (e.g. a SigmaOS mirror).
pub fn aur_git_base() -> String {
    std::env::var("SIGMAOS_AUR_GIT").unwrap_or_else(|_| "https://aur.archlinux.org".to_string())
}

/// Package manager for AUR packages
pub struct PackageManager {
    build_dir: String,
}

impl PackageManager {
    /// Create a new package manager
    pub fn new(build_dir: &str) -> Self {
        Self {
            build_dir: build_dir.to_string(),
        }
    }

    /// Clone package from AUR
    pub fn clone_package(&self, name: &str) -> Result<()> {
        let url = format!("{}/{}.git", aur_git_base(), name);
        let path = format!("{}/{}", self.build_dir, name);

        println!("{} Cloning {} from AUR...", "[INFO]".blue(), name);

        let status = Command::new("git").args(["clone", &url, &path]).status()?;

        if !status.success() {
            anyhow::bail!("Failed to clone package: {}", name);
        }

        Ok(())
    }

    /// Build package from PKGBUILD
    pub fn build_package(&self, name: &str) -> Result<()> {
        let path = format!("{}/{}", self.build_dir, name);

        println!("{} Building {}...", "[INFO]".blue(), name);

        let status = Command::new("makepkg")
            .args(["-si", "--noconfirm"])
            .current_dir(&path)
            .status()?;

        if !status.success() {
            anyhow::bail!("Failed to build package: {}", name);
        }

        println!("{} Successfully built {}", "[SUCCESS]".green(), name);
        Ok(())
    }

    /// Install package
    pub fn install_package(&self, name: &str) -> Result<()> {
        println!("{} Installing {}...", "[INFO]".blue(), name);

        let status = Command::new("pacman")
            .args(["-S", "--noconfirm", name])
            .status()?;

        if !status.success() {
            anyhow::bail!("Failed to install package: {}", name);
        }

        println!("{} Successfully installed {}", "[SUCCESS]".green(), name);
        Ok(())
    }

    /// Remove package
    pub fn remove_package(&self, name: &str) -> Result<()> {
        println!("{} Removing {}...", "[INFO]".blue(), name);

        let status = Command::new("pacman")
            .args(["-Rns", "--noconfirm", name])
            .status()?;

        if !status.success() {
            anyhow::bail!("Failed to remove package: {}", name);
        }

        println!("{} Successfully removed {}", "[SUCCESS]".green(), name);
        Ok(())
    }

    /// List packages installed from AUR (foreign to official repos).
    pub fn foreign_packages(&self) -> Result<Vec<String>> {
        let output = Command::new("pacman")
            .args(["-Qm", "--format", "%n"])
            .output()?;
        if !output.status.success() {
            anyhow::bail!("pacman -Qm failed");
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect())
    }

    /// Installed version of a package (`pacman -Q <name>`), if any.
    pub fn installed_version(&self, name: &str) -> Option<String> {
        let output = Command::new("pacman").args(["-Q", name]).output().ok()?;
        if !output.status.success() {
            return None;
        }
        // "name version" -> version
        String::from_utf8_lossy(&output.stdout)
            .split_whitespace()
            .nth(1)
            .map(|s| s.to_string())
    }

    /// Check if package is installed
    pub fn is_installed(&self, name: &str) -> bool {
        Command::new("pacman")
            .args(["-Q", name])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

impl Default for PackageManager {
    fn default() -> Self {
        Self::new("/tmp/sigmaos-aur")
    }
}

/// Compare two package versions (`pkgver[-pkgrel]`).
/// Numeric segments compare numerically, alpha segments lexically;
/// digits sort before letters. Returns Ordering of a vs b.
pub fn vercmp(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let split = |v: &str| {
        v.rsplit_once('-')
            .map(|(up, rel)| (up.to_string(), rel.to_string()))
            .unwrap_or_else(|| (v.to_string(), String::new()))
    };
    let (au, ar) = split(a);
    let (bu, br) = split(b);
    let up = cmp_segments(&au, &bu);
    if up != Ordering::Equal {
        return up;
    }
    cmp_segments(&ar, &br)
}

fn cmp_segments(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();
    loop {
        match (ai.peek().copied(), bi.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ca), Some(cb)) => {
                let na = ca.is_ascii_digit();
                let nb = cb.is_ascii_digit();
                if na && nb {
                    // compare full digit runs numerically
                    let ra = take_digits(&mut ai);
                    let rb = take_digits(&mut bi);
                    let (la, lb) = (ra.trim_start_matches('0'), rb.trim_start_matches('0'));
                    let ord = la.len().cmp(&lb.len()).then_with(|| la.cmp(lb));
                    if ord != Ordering::Equal {
                        return ord;
                    }
                } else if na != nb {
                    // digits sort before letters
                    return if na {
                        Ordering::Less
                    } else {
                        Ordering::Greater
                    };
                } else {
                    if ca != cb {
                        return ca.cmp(&cb);
                    }
                    ai.next();
                    bi.next();
                }
            }
        }
    }
}

fn take_digits(it: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut s = String::new();
    while let Some(&c) = it.peek() {
        if !c.is_ascii_digit() {
            break;
        }
        s.push(c);
        it.next();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    #[test]
    fn test_vercmp_orders_versions_aaa() {
        // Arrange & Act & Assert
        assert_eq!(vercmp("1.2.3", "1.2.3"), Ordering::Equal);
        assert_eq!(vercmp("1.10", "1.9"), Ordering::Greater); // numeric, not lexical
        assert_eq!(vercmp("1.0-1", "1.0-2"), Ordering::Less); // pkgrel
        assert_eq!(vercmp("2.0", "1.9.9"), Ordering::Greater);
        assert_eq!(vercmp("1.0a", "1.0"), Ordering::Greater); // alpha > end
        assert_eq!(vercmp("1.0-1", "1.0"), Ordering::Greater); // release beats none
    }
}
