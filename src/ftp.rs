use anyhow::{Context, Result};
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Color, Row, Table};
use indicatif::{ProgressBar, ProgressStyle};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;
use suppaftp::FtpStream;

pub struct Ps3Ftp {
    host: String,
    port: u16,
    user: String,
    pass: String,
    stream: Option<FtpStream>,
}

impl Ps3Ftp {
    pub fn connect(host: &str, port: u16, user: &str, pass: &str) -> Result<Self> {
        let mut ftp = Self {
            host: host.to_string(),
            port,
            user: user.to_string(),
            pass: pass.to_string(),
            stream: None,
        };
        ftp.ensure_connected()?;
        Ok(ftp)
    }

    fn ensure_connected(&mut self) -> Result<&mut FtpStream> {
        if self.stream.is_some() {
            return Ok(self.stream.as_mut().unwrap());
        }

        let addr = format!("{}:{}", self.host, self.port);
        let mut stream = FtpStream::connect(&addr)
            .with_context(|| format!("Failed to connect to FTP server at {}", addr))?;
        stream
            .login(&self.user, &self.pass)
            .with_context(|| "FTP Login failed")?;

        self.stream = Some(stream);
        Ok(self.stream.as_mut().unwrap())
    }

    fn reconnect(&mut self) -> Result<&mut FtpStream> {
        self.stream = None;
        sleep(Duration::from_millis(500));
        self.ensure_connected()
    }

    pub fn list(&mut self, path: &str) -> Result<()> {
        let clean_path = if path.is_empty() { "/" } else { path };
        let entries = {
            let stream = self.ensure_connected()?;
            stream
                .list(Some(clean_path))
                .with_context(|| format!("Failed to list directory {}", clean_path))?
        };

        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .set_header(Row::from(vec![
                Cell::new("Permissions").fg(Color::Cyan),
                Cell::new("Owner").fg(Color::Cyan),
                Cell::new("Size").fg(Color::Cyan),
                Cell::new("Date").fg(Color::Cyan),
                Cell::new("Name").fg(Color::Green),
            ]));

        for line in entries {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 9 {
                let perms = parts[0];
                let owner = parts[2];
                let size_raw: u64 = parts[4].parse().unwrap_or(0);
                let size_str = format_bytes(size_raw);
                let date = format!("{} {} {}", parts[5], parts[6], parts[7]);
                let name = parts[8..].join(" ");

                let name_cell = if perms.starts_with('d') {
                    Cell::new(format!("{}/", name)).fg(Color::Blue)
                } else if name.ends_with(".iso") || name.ends_with(".ISO") {
                    Cell::new(name).fg(Color::Yellow)
                } else if name.ends_with(".pkg") || name.ends_with(".PKG") {
                    Cell::new(name).fg(Color::Magenta)
                } else {
                    Cell::new(name)
                };

                table.add_row(Row::from(vec![
                    Cell::new(perms),
                    Cell::new(owner),
                    Cell::new(size_str),
                    Cell::new(date),
                    name_cell,
                ]));
            } else {
                table.add_row(Row::from(vec![Cell::new(&line)]));
            }
        }

        println!("{}", table);
        Ok(())
    }

    pub fn get_remote_file_sizes(&mut self, remote_dir: &str) -> HashMap<String, u64> {
        let mut sizes = HashMap::new();
        if let Ok(stream) = self.ensure_connected() {
            if let Ok(entries) = stream.list(Some(remote_dir)) {
                for line in entries {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 9 {
                        let size: u64 = parts[4].parse().unwrap_or(0);
                        let name = parts[8..].join(" ");
                        sizes.insert(name, size);
                    }
                }
            }
        }
        sizes
    }

    pub fn upload(&mut self, local_path: &Path, remote_path: &str) -> Result<()> {
        if local_path.is_dir() {
            self.upload_directory(local_path, remote_path)
        } else {
            self.upload_single_file_with_retry(local_path, remote_path, 1, 1)
        }
    }

    pub fn upload_directory(&mut self, local_dir: &Path, remote_dest: &str) -> Result<()> {
        let mut entries: Vec<PathBuf> = Vec::new();
        for entry in std::fs::read_dir(local_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                entries.push(path);
            }
        }
        entries.sort();

        let total_files = entries.len();
        println!(
            "Found {} files in {:?} to upload to {}...",
            total_files, local_dir, remote_dest
        );

        let remote_sizes = self.get_remote_file_sizes(remote_dest);

        for (idx, file_path) in entries.iter().enumerate() {
            let file_name = file_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let local_size = file_path.metadata()?.len();

            if let Some(&remote_size) = remote_sizes.get(file_name.as_ref()) {
                if remote_size == local_size {
                    println!(
                        "[{}/{}] (Skipped) {} already complete on PS3.",
                        idx + 1,
                        total_files,
                        file_name
                    );
                    continue;
                }
            }

            self.upload_single_file_with_retry(
                file_path,
                remote_dest,
                idx + 1,
                total_files,
            )?;
            sleep(Duration::from_millis(300));
        }

        println!("\nDirectory upload finished successfully!");
        Ok(())
    }

    fn upload_single_file_with_retry(
        &mut self,
        local_path: &Path,
        remote_dest: &str,
        current: usize,
        total: usize,
    ) -> Result<()> {
        let file_name = local_path
            .file_name()
            .context("Invalid local file path")?
            .to_string_lossy();
        let total_size = local_path.metadata()?.len();

        let target_remote = if remote_dest.ends_with('/') || !remote_dest.contains('.') {
            format!("{}/{}", remote_dest.trim_end_matches('/'), file_name)
        } else {
            remote_dest.to_string()
        };

        const MAX_ATTEMPTS: u32 = 4;
        for attempt in 1..=MAX_ATTEMPTS {
            if attempt > 1 {
                println!(
                    "Retrying {} (attempt {}/{}) in 2s...",
                    file_name, attempt, MAX_ATTEMPTS
                );
                sleep(Duration::from_secs(2));
                let _ = self.reconnect();
            }

            println!(
                "[{}/{}] Uploading {} ({}) -> {}...",
                current,
                total,
                file_name,
                format_bytes(total_size),
                target_remote
            );

            let pb = ProgressBar::new(total_size);
            pb.set_style(
                ProgressStyle::default_bar()
                    .template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})")?
                    .progress_chars("#>-"),
            );

            let file = match File::open(local_path) {
                Ok(f) => f,
                Err(e) => return Err(e.into()),
            };

            let mut wrapped = ProgressReader {
                reader: file,
                pb: pb.clone(),
            };

            let stream_res = self.ensure_connected();
            if stream_res.is_err() {
                continue;
            }
            let stream = stream_res.unwrap();

            match stream.put_file(&target_remote, &mut wrapped) {
                Ok(_) => {
                    pb.finish_with_message("Done");
                    println!("-> Completed {}", file_name);
                    return Ok(());
                }
                Err(e) => {
                    pb.abandon_with_message("Failed");
                    eprintln!("Upload error on {}: {}", file_name, e);
                    self.stream = None;
                }
            }
        }

        anyhow::bail!("Failed to upload {} after {} attempts", file_name, MAX_ATTEMPTS);
    }

    pub fn download(&mut self, remote_path: &str, local_path: &Path) -> Result<()> {
        let file_name = remote_path.split('/').last().unwrap_or("downloaded_file");
        let target_local = if local_path.is_dir() {
            local_path.join(file_name)
        } else {
            local_path.to_path_buf()
        };

        println!("Downloading {} -> {:?}...", remote_path, target_local);

        let size = {
            let stream = self.ensure_connected()?;
            stream.size(remote_path).unwrap_or(0) as u64
        };

        let pb = if size > 0 {
            let bar = ProgressBar::new(size);
            bar.set_style(
                ProgressStyle::default_bar()
                    .template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})")?
                    .progress_chars("#>-"),
            );
            bar
        } else {
            ProgressBar::new_spinner()
        };

        let file = File::create(&target_local)?;
        let mut wrapped = ProgressWriter {
            writer: file,
            pb: pb.clone(),
        };

        let stream = self.ensure_connected()?;
        stream
            .retr(remote_path, |data| {
                std::io::copy(data, &mut wrapped)
                    .map(|_| ())
                    .map_err(suppaftp::FtpError::ConnectionError)
            })
            .with_context(|| format!("FTP retr failed for {}", remote_path))?;

        pb.finish_with_message("Download complete!");
        println!("Successfully saved to {:?}!", target_local);
        Ok(())
    }

    pub fn delete(&mut self, remote_path: &str) -> Result<()> {
        let stream = self.ensure_connected()?;
        stream
            .rm(remote_path)
            .with_context(|| format!("Failed to delete {}", remote_path))?;
        println!("Deleted remote file: {}", remote_path);
        Ok(())
    }
}

struct ProgressReader<R: Read> {
    reader: R,
    pb: ProgressBar,
}

impl<R: Read> Read for ProgressReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.reader.read(buf)?;
        self.pb.inc(n as u64);
        Ok(n)
    }
}

struct ProgressWriter<W: Write> {
    writer: W,
    pb: ProgressBar,
}

impl<W: Write> Write for ProgressWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.writer.write(buf)?;
        self.pb.inc(n as u64);
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.writer.flush()
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
