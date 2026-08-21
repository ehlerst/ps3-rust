use anyhow::{Context, Result};
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Color, Row, Table};
use indicatif::{ProgressBar, ProgressStyle};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use suppaftp::FtpStream;

pub struct Ps3Ftp {
    stream: FtpStream,
}

impl Ps3Ftp {
    pub fn connect(host: &str, port: u16, user: &str, pass: &str) -> Result<Self> {
        let addr = format!("{}:{}", host, port);
        let mut stream = FtpStream::connect(&addr)
            .with_context(|| format!("Failed to connect to FTP server at {}", addr))?;
        stream
            .login(user, pass)
            .with_context(|| "FTP Login failed")?;
        Ok(Self { stream })
    }

    pub fn list(&mut self, path: &str) -> Result<()> {
        let clean_path = if path.is_empty() { "/" } else { path };
        let entries = self
            .stream
            .list(Some(clean_path))
            .with_context(|| format!("Failed to list directory {}", clean_path))?;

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

    pub fn upload(&mut self, local_path: &Path, remote_path: &str) -> Result<()> {
        let file_name = local_path
            .file_name()
            .context("Invalid local file path")?
            .to_string_lossy();
        let total_size = local_path.metadata()?.len();

        let target_remote = if remote_path.ends_with('/') || remote_path.is_empty() {
            format!("{}/{}", remote_path.trim_end_matches('/'), file_name)
        } else {
            remote_path.to_string()
        };

        println!(
            "Uploading {} ({}) -> {}...",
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

        let file = File::open(local_path)?;
        let mut wrapped = ProgressReader {
            reader: file,
            pb: pb.clone(),
        };

        self.stream
            .put_file(&target_remote, &mut wrapped)
            .with_context(|| format!("FTP put_file failed for {}", target_remote))?;

        pb.finish_with_message("Upload complete!");
        println!("Successfully uploaded {}!", target_remote);
        Ok(())
    }

    pub fn download(&mut self, remote_path: &str, local_path: &Path) -> Result<()> {
        let file_name = remote_path.split('/').last().unwrap_or("downloaded_file");
        let target_local = if local_path.is_dir() {
            local_path.join(file_name)
        } else {
            local_path.to_path_buf()
        };

        println!("Downloading {} -> {:?}...", remote_path, target_local);

        let size = self.stream.size(remote_path).unwrap_or(0) as u64;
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

        self.stream
            .retr(remote_path, |data| {
                std::io::copy(data, &mut wrapped)
                    .map(|_| ())
                    .map_err(|e| suppaftp::FtpError::ConnectionError(e))
            })
            .with_context(|| format!("FTP retr failed for {}", remote_path))?;

        pb.finish_with_message("Download complete!");
        println!("Successfully saved to {:?}!", target_local);
        Ok(())
    }

    pub fn delete(&mut self, remote_path: &str) -> Result<()> {
        self.stream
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
