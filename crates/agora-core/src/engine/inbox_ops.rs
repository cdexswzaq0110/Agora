//! 稍後看 on the engine (v0.10): add what you pasted, gather what the program can read itself
//! (page text, subtitles, video frames), ask one CLI model for a key-point note — read-only, on
//! your subscription, behind the quota guard — and file it by category into the Obsidian vault.
//! One item at a time; the list survives restarts (an item caught mid-way starts again).

use anyhow::{anyhow, bail, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::Engine;
use crate::inbox::{self, InboxItem, ItemStatus, Kind};
use crate::model::*;
use crate::provider::{Provider, ProviderEvent, TurnRequest};

/// An uploaded image or video.
pub const MAX_UPLOAD_BYTES: usize = 300 * 1024 * 1024;
const FETCH_LIMIT_BYTES: usize = 3 * 1024 * 1024;
const VIDEO_FRAMES: u32 = 6;
/// Speech to text: the longest video, and the time one transcription may take.
const MAX_SPEECH_SECS: f64 = 3.0 * 3600.0;
const SPEECH_TIMEOUT_SECS: u64 = 45 * 60;
const TRANSCRIBE: &str = include_str!("../transcribe.py");

#[derive(Clone, Debug, Serialize)]
pub struct InboxTools {
    pub yt_dlp: bool,
    pub ffmpeg: bool,
    /// The Python that turns speech into text, when one is set.
    pub whisper_python: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct InboxView {
    pub items: Vec<InboxItem>,
    /// Absolute path of the vault.
    pub vault: String,
    pub categories: Vec<String>,
    pub unread: usize,
    pub tools: InboxTools,
}

fn tool(names: &[&str]) -> Option<PathBuf> {
    crate::provider::resolve::find_in_path(names)
}

fn default_vault() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    home.join("Documents").join("Agora 筆記庫")
}

async fn run_tool(exe: &Path, args: &[&str], cwd: &Path, secs: u64) -> Result<std::process::Output> {
    let mut cmd = crate::provider::proc::command(exe);
    cmd.args(args).current_dir(cwd).stdin(std::process::Stdio::null()).kill_on_drop(true);
    let out = tokio::time::timeout(Duration::from_secs(secs), cmd.output()).await.map_err(|_| anyhow!("{} 逾時", exe.display()))??;
    Ok(out)
}

/// The last line a tool wrote to stderr. Windows programs may answer in the system code page; that
/// would only show as garbage, so it is left out.
fn last_error(out: &std::process::Output) -> String {
    let text = std::str::from_utf8(&out.stderr).unwrap_or("");
    text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("沒有說明原因").trim().to_string()
}

impl Engine {
    pub fn inbox_vault(&self) -> PathBuf {
        self.settings().obsidian_vault.filter(|p| !p.trim().is_empty()).map(PathBuf::from).unwrap_or_else(default_vault)
    }

    /// Point 稍後看 at another vault (an existing Obsidian vault is fine: Agora only writes under
    /// `稍後看/`). Existing notes stay where they are.
    pub fn set_inbox_vault(&self, path: &str) -> Result<PathBuf> {
        let p = PathBuf::from(path.trim());
        if !p.is_absolute() {
            bail!("請填完整路徑，例如 C:\\Users\\你\\Documents\\我的筆記庫");
        }
        std::fs::create_dir_all(p.join(inbox::ROOT)).map_err(|e| anyhow!("無法建立資料夾 {}：{e}", p.display()))?;
        self.update_settings(|s| s.obsidian_vault = Some(p.display().to_string()))?;
        self.inbox_reindex();
        Ok(p)
    }

    /// Speech to text for videos without subtitles: a Python that has `faster-whisper`. It is run
    /// once here, so a wrong path is refused now and not at the first video. Empty turns it off.
    pub async fn set_whisper_python(&self, path: &str) -> Result<Option<String>> {
        let path = path.trim().trim_matches('"');
        if path.is_empty() {
            self.update_settings(|s| s.whisper_python = None)?;
            return Ok(None);
        }
        let p = PathBuf::from(path);
        if !p.is_absolute() || !p.is_file() {
            bail!("找不到這個檔案，請填 python.exe 的完整路徑，例如 D:\\Whisper\\.venv\\Scripts\\python.exe");
        }
        let out = run_tool(&p, &["-I", "-X", "utf8", "-c", "import faster_whisper; print('faster-whisper ok')"], self.store.root(), 90).await?;
        if !String::from_utf8_lossy(&out.stdout).contains("faster-whisper ok") {
            bail!("這個程式不能用 faster-whisper（{}）。在它的環境執行 pip install faster-whisper 後再試", last_error(&out));
        }
        self.update_settings(|s| s.whisper_python = Some(p.display().to_string()))?;
        Ok(Some(p.display().to_string()))
    }

    pub fn inbox_categories(&self) -> Vec<String> {
        let root = self.inbox_vault().join(inbox::ROOT);
        let mut v: Vec<String> = std::fs::read_dir(&root)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().is_dir())
                    .filter_map(|e| e.file_name().to_str().map(str::to_string))
                    .filter(|n| !n.starts_with('_') && !n.starts_with('.'))
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    }

    pub fn inbox_view(self: &Arc<Self>) -> InboxView {
        let items = self.store.inbox();
        if items.iter().any(|i| matches!(i.status, ItemStatus::Pending | ItemStatus::Working)) {
            self.inbox_kick();
        }
        InboxView {
            unread: items.iter().filter(|i| i.status == ItemStatus::Done && !i.read).count(),
            vault: self.inbox_vault().display().to_string(),
            categories: self.inbox_categories(),
            tools: InboxTools {
                yt_dlp: tool(&["yt-dlp.exe", "yt-dlp"]).is_some(),
                ffmpeg: tool(&["ffmpeg.exe", "ffmpeg"]).is_some(),
                whisper_python: self.settings().whisper_python,
            },
            items,
        }
    }

    fn inbox_update(&self, id: &str, f: impl FnOnce(&mut InboxItem)) -> Option<InboxItem> {
        let _g = self.inbox_lock.lock().unwrap();
        let mut items = self.store.inbox();
        let it = items.iter_mut().find(|i| i.id == id)?;
        f(it);
        let out = it.clone();
        let _ = self.store.save_inbox(&items);
        Some(out)
    }

    fn inbox_push(&self, item: InboxItem) -> Result<()> {
        let _g = self.inbox_lock.lock().unwrap();
        let mut items = self.store.inbox();
        items.insert(0, item);
        self.store.save_inbox(&items)
    }

    fn new_item(kind: Kind, source: String) -> InboxItem {
        let title = match kind {
            Kind::Text => crate::compact::truncate_chars(source.lines().next().unwrap_or("文字"), 30),
            _ => crate::compact::truncate_chars(&source, 60),
        };
        InboxItem {
            id: new_id("ib"),
            kind,
            source,
            title,
            status: ItemStatus::Pending,
            category: String::new(),
            tags: vec![],
            basis: String::new(),
            summary: String::new(),
            note_path: None,
            attachment: None,
            error: None,
            read: false,
            created_at: now_ms(),
            done_at: None,
            provider: None,
        }
    }

    /// Links (and longer text) pasted at once: one item each.
    pub fn inbox_add_text(self: &Arc<Self>, text: &str) -> Result<Vec<InboxItem>> {
        let parts = inbox::split_input(text);
        if parts.is_empty() {
            bail!("沒有找到網址；要整理一段文字，請貼至少 20 個字");
        }
        let mut added = Vec::new();
        for (kind, source) in parts {
            let item = Self::new_item(kind, source);
            self.inbox_push(item.clone())?;
            added.push(item);
        }
        self.inbox_kick();
        Ok(added)
    }

    /// A pasted or dropped image or video file.
    pub fn inbox_add_file(self: &Arc<Self>, name: &str, bytes: &[u8]) -> Result<InboxItem> {
        let kind = inbox::kind_for_file(name).ok_or_else(|| anyhow!("只支援圖片（png、jpg、gif、webp）和影片（mp4、mov、mkv、webm）"))?;
        if bytes.is_empty() {
            bail!("檔案是空的");
        }
        if bytes.len() > MAX_UPLOAD_BYTES {
            bail!("檔案超過 {} MB", MAX_UPLOAD_BYTES / 1024 / 1024);
        }
        let item = Self::new_item(kind, inbox::safe_name(name, 80, "檔案"));
        let dir = self.store.inbox_dir(&item.id);
        std::fs::create_dir_all(&dir)?;
        let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
        let stored = if kind == Kind::Image { format!("image.{ext}") } else { format!("video.{ext}") };
        std::fs::write(dir.join(&stored), bytes)?;
        self.inbox_push(item.clone())?;
        self.inbox_kick();
        Ok(item)
    }

    /// 已看／未看 — also written into the note's `status:` property.
    pub fn inbox_mark(&self, id: &str, read: bool) -> Result<InboxItem> {
        let item = self.inbox_update(id, |i| i.read = read).ok_or_else(|| anyhow!("找不到這一則"))?;
        if let Some(rel) = &item.note_path {
            let path = self.inbox_vault().join(rel);
            if let Ok(text) = std::fs::read_to_string(&path) {
                let _ = std::fs::write(&path, inbox::set_status(&text, read));
            }
        }
        self.inbox_reindex();
        Ok(item)
    }

    /// Remove from the list. The note in the vault is yours and stays.
    pub fn inbox_remove(&self, id: &str) -> Result<()> {
        {
            let _g = self.inbox_lock.lock().unwrap();
            let mut items = self.store.inbox();
            let before = items.len();
            items.retain(|i| i.id != id);
            if items.len() == before {
                bail!("找不到這一則");
            }
            self.store.save_inbox(&items)?;
        }
        let _ = std::fs::remove_dir_all(self.store.inbox_dir(id));
        self.inbox_reindex();
        Ok(())
    }

    pub fn inbox_retry(self: &Arc<Self>, id: &str) -> Result<InboxItem> {
        let item = self
            .inbox_update(id, |i| {
                if i.status != ItemStatus::Working {
                    i.status = ItemStatus::Pending;
                    i.error = None;
                }
            })
            .ok_or_else(|| anyhow!("找不到這一則"))?;
        self.inbox_kick();
        Ok(item)
    }

    /// The vault's `稍後看/首頁.md`, rebuilt from the list.
    pub fn inbox_reindex(&self) {
        let root = self.inbox_vault().join(inbox::ROOT);
        if std::fs::create_dir_all(&root).is_ok() {
            let _ = std::fs::write(root.join(inbox::INDEX), inbox::render_index(&self.store.inbox()));
        }
    }

    fn inbox_kick(self: &Arc<Self>) {
        if self.inbox_running.swap(true, Ordering::SeqCst) {
            return;
        }
        let e = self.clone();
        tokio::spawn(async move {
            loop {
                // An item left 「整理中」 by a restart is simply started again.
                let next = {
                    let _g = e.inbox_lock.lock().unwrap();
                    let mut items = e.store.inbox();
                    let pick = items.iter_mut().rev().find(|i| matches!(i.status, ItemStatus::Pending | ItemStatus::Working));
                    pick.map(|i| {
                        i.status = ItemStatus::Working;
                        i.clone()
                    })
                    .inspect(|_| {
                        let _ = e.store.save_inbox(&items);
                    })
                };
                let Some(item) = next else { break };
                match e.inbox_process(&item).await {
                    Ok(done) => {
                        let _ = e.inbox_update(&item.id, |i| *i = done);
                    }
                    Err(err) => {
                        let _ = e.inbox_update(&item.id, |i| {
                            i.status = ItemStatus::Failed;
                            i.error = Some(format!("{err:#}"));
                        });
                    }
                }
                e.inbox_reindex();
            }
            e.inbox_running.store(false, Ordering::SeqCst);
        });
    }

    /// Material the program read itself: `(what the model gets, in words; the text; files in the
    /// working folder for the model to open)`.
    async fn inbox_gather(&self, item: &InboxItem, dir: &Path) -> Result<(String, String, Vec<String>)> {
        match item.kind {
            Kind::Text => Ok(("你貼上的文字".into(), inbox::clip(&item.source, inbox::MAX_MATERIAL_CHARS), vec![])),
            Kind::Web => self.inbox_fetch_page(&item.source).await,
            Kind::Video => self.inbox_video(&item.source, dir).await,
            Kind::Image => {
                let file = std::fs::read_dir(dir)?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with("image.")).ok_or_else(|| anyhow!("找不到圖片檔"))?;
                Ok(("圖片".into(), format!("（圖片在工作目錄的 {file}）"), vec![file]))
            }
            Kind::VideoFile => self.inbox_frames(dir).await,
        }
    }

    async fn inbox_fetch_page(&self, url: &str) -> Result<(String, String, Vec<String>)> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(25))
            .user_agent(format!("Mozilla/5.0 (compatible; Agora/{})", crate::VERSION))
            .build()?;
        let resp = client.get(url).send().await.map_err(|e| anyhow!("打不開網址：{e}"))?;
        let ctype = resp.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
        if !resp.status().is_success() {
            return Ok((format!("網頁讀不到（HTTP {}），只有網址", resp.status().as_u16()), format!("網址：{url}"), vec![]));
        }
        if ctype.contains("pdf") {
            return Ok(("PDF 檔（Agora 讀不到內容），只有網址".into(), format!("網址：{url}"), vec![]));
        }
        let bytes = resp.bytes().await?;
        let html = String::from_utf8_lossy(&bytes[..bytes.len().min(FETCH_LIMIT_BYTES)]).into_owned();
        let (title, desc, text) = if ctype.contains("html") || html.trim_start().starts_with('<') { inbox::html_to_text(&html) } else { (String::new(), String::new(), html) };
        let n = text.chars().count();
        let clipped = inbox::clip(&text, inbox::MAX_MATERIAL_CHARS);
        let basis = if n < 50 {
            "網頁內容讀不到（可能要登入或由 JavaScript 產生），只有標題與簡介".to_string()
        } else if n < 300 {
            "網頁全文（內容很短）".to_string()
        } else if clipped.len() < text.len() {
            "網頁全文（太長，中間有省略）".to_string()
        } else {
            "網頁全文".to_string()
        };
        Ok((basis, format!("標題：{title}\n簡介：{desc}\n\n內文：\n{clipped}"), vec![]))
    }

    async fn inbox_video(&self, url: &str, dir: &Path) -> Result<(String, String, Vec<String>)> {
        let Some(ytdlp) = tool(&["yt-dlp.exe", "yt-dlp"]) else {
            let (_, material, files) = self.inbox_fetch_page(url).await?;
            return Ok(("只有影片頁的標題與簡介（沒有安裝 yt-dlp，讀不到字幕）".into(), material, files));
        };
        std::fs::create_dir_all(dir)?;
        let meta = run_tool(&ytdlp, &["-J", "--skip-download", "--no-playlist", "--no-warnings", "--no-update", url], dir, 90).await?;
        if !meta.status.success() {
            // Still a note: the video page's own title and description. An outdated yt-dlp is the
            // usual cause (2026-12-02: 2025.09 could not read YouTube any more) — say how to fix it.
            let why = inbox::video_error(&String::from_utf8_lossy(&meta.stderr));
            let (_, material, files) = self.inbox_fetch_page(url).await?;
            return Ok((format!("只有影片頁的標題與簡介（{why}）"), material, files));
        }
        let v: serde_json::Value = serde_json::from_slice(&meta.stdout).unwrap_or_default();
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let seconds = v.get("duration").and_then(|d| d.as_f64());
        let minutes = seconds.map(inbox::length_words).unwrap_or_default();
        let chapters = v
            .get("chapters")
            .and_then(|c| c.as_array())
            .map(|a| a.iter().filter_map(|c| c.get("title").and_then(|t| t.as_str())).collect::<Vec<_>>().join("、"))
            .unwrap_or_default();
        let _ = run_tool(
            &ytdlp,
            &["--skip-download", "--no-playlist", "--no-warnings", "--no-update", "--write-subs", "--write-auto-subs", "--sub-langs", "zh-Hant,zh-TW,zh-Hans,zh,en,en-orig,ja", "--sub-format", "vtt", "-o", "sub.%(ext)s", url],
            dir,
            120,
        )
        .await;
        let mut subs: Vec<PathBuf> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "vtt")).collect();
        let rank = |p: &PathBuf| {
            let n = p.file_name().map(|f| f.to_string_lossy().to_lowercase()).unwrap_or_default();
            ["zh-hant", "zh-tw", "zh-hans", "zh.", "en-orig", "en.", "ja."].iter().position(|l| n.contains(l)).unwrap_or(99)
        };
        subs.sort_by_key(rank);
        let mut transcript = subs.first().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| inbox::vtt_to_text(&t)).unwrap_or_default();
        let mut heading = "字幕";
        let basis = if transcript.chars().count() > 50 {
            format!("影片字幕{}（{minutes}）", if subs.first().is_some_and(|p| p.to_string_lossy().contains("orig") || rank(p) > 3) { "（自動產生或外文）" } else { "" })
        } else {
            match self.inbox_speech(&ytdlp, url, seconds, dir).await {
                Ok(text) => {
                    transcript = text;
                    heading = "語音自動轉錄（沒有人校對，人名、產品名和同音字可能有錯，請依上下文判讀）";
                    format!("影片的語音，自動轉成文字（{minutes}，可能有錯字；沒有看畫面）")
                }
                Err(why) => format!("只有影片的標題、簡介與章節（這支影片沒有字幕；{why}）"),
            }
        };
        let material = format!(
            "標題：{}\n頻道：{}\n長度：{minutes}\n章節：{chapters}\n簡介：\n{}\n\n{heading}：\n{}",
            s("title"),
            s("uploader"),
            inbox::clip(&s("description"), 3000),
            inbox::clip(&transcript, inbox::MAX_MATERIAL_CHARS)
        );
        Ok((basis, material, vec![]))
    }

    /// No subtitles: fetch the sound only and turn it into text on this computer. The sound file is
    /// removed afterwards, whatever happened. The error says what you can do about it.
    async fn inbox_speech(&self, ytdlp: &Path, url: &str, seconds: Option<f64>, dir: &Path) -> Result<String> {
        let python = self.settings().whisper_python.ok_or_else(|| anyhow!("要聽聲音，請在電腦上的稍後看頁面底部設定「語音轉文字」，再按「重新整理」"))?;
        match seconds {
            None => bail!("不知道長度，可能是直播，沒有轉錄"),
            Some(s) if s > MAX_SPEECH_SECS => bail!("超過 {:.0} 小時，沒有轉錄", MAX_SPEECH_SECS / 3600.0),
            Some(_) => {}
        }
        let sound = || -> Vec<PathBuf> {
            let named = |p: &PathBuf| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("sound."));
            std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.path()).filter(named).collect()).unwrap_or_default()
        };
        let clear = || sound().iter().for_each(|p| drop(std::fs::remove_file(p)));
        clear();
        let result = async {
            let got = run_tool(ytdlp, &["--no-playlist", "--no-warnings", "--no-update", "--no-progress", "-f", "ba/b", "--max-filesize", "500M", "-o", "sound.%(ext)s", url], dir, 600).await?;
            let file = sound().into_iter().find(|p| p.extension().is_some_and(|x| x != "part" && x != "ytdl"));
            let Some(file) = file.filter(|_| got.status.success()) else {
                bail!("抓不到聲音，可能檔案太大或沒有音軌：{}", last_error(&got));
            };
            std::fs::write(dir.join("transcribe.py"), TRANSCRIBE)?;
            let _ = std::fs::remove_file(dir.join("speech.txt"));
            let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let out = run_tool(Path::new(&python), &["-I", "-X", "utf8", "transcribe.py", &name, "speech.txt"], dir, SPEECH_TIMEOUT_SECS).await?;
            if !out.status.success() {
                let err = String::from_utf8_lossy(&out.stderr).into_owned();
                if err.contains("NO_MODEL") {
                    bail!("語音轉文字沒有可用的模型，或模型跑不起來：{}", crate::compact::truncate_chars(err.split("NO_MODEL").nth(1).unwrap_or("").trim(), 300));
                }
                bail!("語音轉文字失敗：{}", last_error(&out));
            }
            let text = std::fs::read_to_string(dir.join("speech.txt"))?;
            if text.chars().count() < 20 {
                bail!("聽不到說話的內容，可能只有音樂");
            }
            Ok(text)
        }
        .await;
        clear();
        result
    }

    async fn inbox_frames(&self, dir: &Path) -> Result<(String, String, Vec<String>)> {
        let ffmpeg = tool(&["ffmpeg.exe", "ffmpeg"]).ok_or_else(|| anyhow!("整理影片檔需要 ffmpeg（例如 `winget install Gyan.FFmpeg`）"))?;
        let video = std::fs::read_dir(dir)?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.starts_with("video.")).ok_or_else(|| anyhow!("找不到影片檔"))?;
        let seconds = match tool(&["ffprobe.exe", "ffprobe"]) {
            Some(probe) => run_tool(&probe, &["-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", &video], dir, 60)
                .await
                .ok()
                .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f64>().ok())
                .unwrap_or(60.0),
            None => 60.0,
        };
        let every = (seconds / f64::from(VIDEO_FRAMES)).max(1.0);
        let vf = format!("fps=1/{every:.2},scale=960:-2");
        let frames = VIDEO_FRAMES.to_string();
        let out = run_tool(&ffmpeg, &["-hide_banner", "-loglevel", "error", "-y", "-i", &video, "-vf", &vf, "-frames:v", &frames, "frame_%02d.jpg"], dir, 300).await?;
        if !out.status.success() {
            bail!("ffmpeg 截不到畫面：{}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("").trim());
        }
        let mut files: Vec<String> = std::fs::read_dir(dir)?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("frame_")).collect();
        files.sort();
        if files.is_empty() {
            bail!("ffmpeg 沒有截到任何畫面");
        }
        Ok((format!("影片的 {} 張畫面（約 {:.0} 秒，沒有聽聲音）", files.len(), seconds), format!("（影片畫面在工作目錄的 {}）", files.join("、")), files))
    }

    fn inbox_provider(&self, vision: bool) -> Option<Arc<dyn Provider>> {
        if !vision {
            return self.digest_provider(None);
        }
        let ready = |p: &Arc<dyn Provider>| self.health_of(p.id()).is_some_and(|h| h.ok) && self.quota_block(p.id()).is_none();
        let all = self.providers();
        let claude = |p: &&Arc<dyn Provider>| p.family() == Family::Claude && ready(p);
        all.iter().filter(|p| !p.is_mock()).find(claude).or_else(|| all.iter().filter(|p| p.is_mock()).find(claude)).cloned()
    }

    async fn inbox_process(&self, item: &InboxItem) -> Result<InboxItem> {
        let dir = self.store.inbox_dir(&item.id);
        std::fs::create_dir_all(&dir)?;
        let (basis, material, files) = self.inbox_gather(item, &dir).await?;
        if self.health.read().unwrap().is_empty() {
            self.refresh_health().await;
        }
        let provider = self.inbox_provider(item.kind.needs_vision()).ok_or_else(|| {
            if item.kind.needs_vision() {
                anyhow!("圖片和影片畫面要由 Claude 讀，但 Claude 現在沒有就緒或額度不足")
            } else {
                anyhow!("沒有就緒、而且額度足夠的 CLI 模型")
            }
        })?;
        let settings = self.settings();
        let (tx, mut rx) = mpsc::unbounded_channel();
        let req = TurnRequest {
            prompt: inbox::ask_note(item.kind, &item.source, &basis, &material, &files, &self.inbox_categories()),
            model: settings.default_models.get(provider.id()).cloned().filter(|m| !m.is_empty()),
            cwd: dir.clone(),
            access: Access::ReadOnly,
            timeout: Duration::from_secs(10 * 60),
            cancel: CancellationToken::new(),
            effort: None,
            clean_config: settings.isolate_cli_config,
            container: None,
        };
        let p = provider.clone();
        let handle = tokio::spawn(async move { p.run(req, tx).await });
        while let Some(ev) = rx.recv().await {
            if let ProviderEvent::Quota(q) = ev {
                self.record_quota(q);
            }
        }
        let out = handle.await.map_err(|e| anyhow!("{e}"))?;
        if !out.ok || out.text.trim().is_empty() {
            bail!(out.error.unwrap_or_else(|| "模型沒有回傳內容".into()));
        }
        let parts = inbox::parse_note(&out.text);
        let mut done = item.clone();
        done.title = inbox::safe_name(if parts.title.is_empty() { &item.title } else { &parts.title }, 40, "未命名");
        done.category = inbox::category_name(&parts.category);
        done.tags = parts.tags;
        done.basis = basis;
        done.summary = parts.body;
        done.provider = Some(provider.display_name());
        done.status = ItemStatus::Done;
        done.error = None;
        done.done_at = Some(now_ms());
        self.inbox_write_note(done, &dir, &files)
    }

    /// Write (or rewrite, after a retry) the note and its attachment into the vault.
    fn inbox_write_note(&self, mut item: InboxItem, dir: &Path, files: &[String]) -> Result<InboxItem> {
        let vault = self.inbox_vault();
        let root = vault.join(inbox::ROOT);
        // A retry may land in another category: remove the earlier note only when it is ours.
        if let Some(old) = item.note_path.take() {
            let p = vault.join(&old);
            if std::fs::read_to_string(&p).is_ok_and(|t| t.contains(&format!("agora_id: {}", item.id))) {
                let _ = std::fs::remove_file(p);
            }
        }
        if let Some(first) = files.first() {
            let ext = first.rsplit_once('.').map(|(_, e)| e).unwrap_or("png");
            let rel = format!("{}/{}/{}.{ext}", inbox::ROOT, inbox::ATTACHMENTS, item.id);
            std::fs::create_dir_all(root.join(inbox::ATTACHMENTS))?;
            std::fs::copy(dir.join(first), vault.join(&rel))?;
            item.attachment = Some(rel);
        }
        let date = super::format_date(item.done_at.unwrap_or_else(now_ms));
        std::fs::create_dir_all(root.join(&item.category))?;
        let mut n = 1;
        let rel = loop {
            let suffix = if n == 1 { String::new() } else { format!(" ({n})") };
            let rel = format!("{}/{}/{date} {}{suffix}.md", inbox::ROOT, item.category, item.title);
            let taken = std::fs::read_to_string(vault.join(&rel)).is_ok_and(|t| !t.contains(&format!("agora_id: {}", item.id)));
            if !taken {
                break rel;
            }
            n += 1;
        };
        item.note_path = Some(rel.clone());
        std::fs::write(vault.join(&rel), inbox::render_note(&item, &date)).map_err(|e| anyhow!("無法寫入筆記 {}：{e}", vault.join(&rel).display()))?;
        Ok(item)
    }
}
