//! Local import and search for complete public-domain Scripture text files.
use anyhow::{Context, Result};
use std::{fs, io::Read, path::{Path, PathBuf}};
use zip::ZipArchive;

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub file_name: String,
    pub line_number: usize,
    pub excerpt: String,
}

fn library_dir() -> Result<PathBuf> {
    let dir = crate::workspace::root()?.join("Scripture");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn allowed_text(path: &Path) -> bool {
    matches!(path.extension().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
        Some("txt" | "usfm" | "xml" | "md"))
}

/// Imports UTF-8 text or a ZIP containing UTF-8 text files. ZIP extraction is
/// restricted to supported text extensions and flattened to avoid path traversal.
pub fn import_file(source: &Path) -> Result<usize> {
    let ext = source.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let dir = library_dir()?;
    if ext == "zip" {
        let file = fs::File::open(source).with_context(|| format!("Could not open {}", source.display()))?;
        let mut archive = ZipArchive::new(file).context("This is not a readable ZIP archive")?;
        let mut imported = 0usize;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            if entry.is_dir() { continue; }
            let name = Path::new(entry.name()).file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            let name_path = Path::new(&name);
            if !allowed_text(name_path) { continue; }
            let mut contents = Vec::new();
            entry.read_to_end(&mut contents)?;
            let text = String::from_utf8(contents).context("A ZIP text entry is not UTF-8")?;
            let target = unique_path(&dir, &name);
            fs::write(target, text)?;
            imported += 1;
        }
        if imported == 0 { anyhow::bail!("The ZIP contained no supported .txt, .usfm, .xml, or .md files."); }
        Ok(imported)
    } else {
        if !allowed_text(source) { anyhow::bail!("Choose a .txt, .usfm, .xml, .md, or ZIP file."); }
        let text = fs::read_to_string(source).context("The selected file must be UTF-8 text.")?;
        let name = source.file_name().and_then(|n| n.to_str()).unwrap_or("imported-text.txt");
        fs::write(unique_path(&dir, name), text)?;
        Ok(1)
    }
}

fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let clean = Path::new(name).file_name().and_then(|n| n.to_str()).unwrap_or("imported-text.txt");
    let candidate = dir.join(clean);
    if !candidate.exists() { return candidate; }
    let stem = Path::new(clean).file_stem().and_then(|s| s.to_str()).unwrap_or("text");
    let ext = Path::new(clean).extension().and_then(|s| s.to_str()).unwrap_or("txt");
    for n in 2..10000 {
        let candidate = dir.join(format!("{stem}-{n}.{ext}"));
        if !candidate.exists() { return candidate; }
    }
    dir.join(format!("{}-{}.{}", stem, std::process::id(), ext))
}

/// Searches imported files line-by-line and returns bounded, source-labelled excerpts.
pub fn search(query: &str, limit: usize) -> Result<Vec<SearchHit>> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() { anyhow::bail!("Enter a word or phrase to search."); }
    let dir = library_dir()?;
    let mut paths: Vec<_> = fs::read_dir(dir)?.filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && allowed_text(p)).collect();
    paths.sort();
    let mut hits = Vec::new();
    for path in paths {
        let contents = fs::read_to_string(&path).with_context(|| format!("Could not read {}", path.display()))?;
        let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        for (index, line) in contents.lines().enumerate() {
            if line.to_lowercase().contains(&needle) {
                let excerpt = line.trim();
                let excerpt = if excerpt.chars().count() > 700 {
                    format!("{}…", excerpt.chars().take(700).collect::<String>())
                } else { excerpt.to_string() };
                hits.push(SearchHit { file_name: name.clone(), line_number: index + 1, excerpt });
                if hits.len() >= limit.max(1) { return Ok(hits); }
            }
        }
    }
    Ok(hits)
}


/// Downloads and installs the fixed public-domain KJV 1769 text archive from eBible.org.
pub fn download_kjv() -> Result<usize> {
    const SOURCE: &str = "https://ebible.org/Scriptures/eng-kjv2006_readaloud.zip";
    let dir = library_dir()?;
    let archive_path = dir.join(".kjv-source-download.zip");
    if archive_path.exists() { fs::remove_file(&archive_path)?; }

    let output = std::process::Command::new("curl")
        .args(["--fail", "--location", "--silent", "--show-error", "--output"])
        .arg(&archive_path)
        .arg(SOURCE)
        .output()
        .context("Could not start curl. Check that curl is available and try again.")?;
    if !output.status.success() {
        let _ = fs::remove_file(&archive_path);
        anyhow::bail!("The KJV download failed: {}", String::from_utf8_lossy(&output.stderr).trim());
    }

    let imported = import_file(&archive_path);
    let _ = fs::remove_file(&archive_path);
    imported
}


/// Downloads the public-domain R. H. Charles 1917 English translation of 1 Enoch
/// from Project Gutenberg and stores it separately from the KJV.
pub fn download_enoch() -> Result<usize> {
    const SOURCE: &str = "https://www.gutenberg.org/cache/epub/77935/pg77935.txt";
    let dir = library_dir()?;
    let temporary = dir.join(".enoch-download-source.txt");
    if temporary.exists() { fs::remove_file(&temporary)?; }
    let output = std::process::Command::new("curl")
        .args(["--fail", "--location", "--silent", "--show-error", "--output"])
        .arg(&temporary)
        .arg(SOURCE)
        .output()
        .context("Could not start curl. Check that curl is available and try again.")?;
    if !output.status.success() {
        let _ = fs::remove_file(&temporary);
        anyhow::bail!("1 Enoch download failed: {}", String::from_utf8_lossy(&output.stderr).trim());
    }
    let result = (|| -> Result<usize> {
        let text = fs::read_to_string(&temporary).context("The downloaded 1 Enoch text was not valid UTF-8.")?;
        if !text.contains("R. H. CHARLES") || !text.contains("*** START OF THE PROJECT GUTENBERG EBOOK") {
            anyhow::bail!("The downloaded file did not match the expected Project Gutenberg 1 Enoch edition.");
        }
        fs::write(unique_path(&dir, "1-Enoch-RH-Charles-1917.txt"), text)?;
        Ok(1)
    })();
    let _ = fs::remove_file(&temporary);
    result
}
