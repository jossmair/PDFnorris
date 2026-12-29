use super::*;
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
};
const VERSION: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/jossmair/PDFnorris/releases/latest";
const RELEASES: &str = "https://github.com/jossmair/PDFnorris/releases";
const LIMIT: u64 = 128 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq)]
enum Channel {
    Store,
    Setup,
    Portable,
}
#[cfg(windows)]
fn channel() -> Channel {
    if windows::ApplicationModel::Package::Current()
        .and_then(|p| p.Id())
        .is_ok()
    {
        return Channel::Store;
    }
    let installed = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{C37B4976-A267-4A3F-A19B-7BD916526746}_is1")
        .and_then(|k| k.get_value::<String, _>("InstallLocation"))
        .ok();
    if let (Some(dir), Ok(exe)) = (installed, std::env::current_exe())
        && exe.parent().is_some_and(|p| {
            p.to_string_lossy()
                .eq_ignore_ascii_case(dir.trim_end_matches('\\'))
        })
    {
        return Channel::Setup;
    }
    Channel::Portable
}
#[cfg(not(windows))]
fn channel() -> Channel {
    Channel::Portable
}

#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(serde::Deserialize, Clone)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}
#[derive(Clone)]
struct Offer {
    tag: String,
    asset: Asset,
}
impl Offer {
    fn url(&self) -> String {
        format!("{RELEASES}/download/{}/{}", self.tag, self.asset.name)
    }
}
fn parse(bytes: &[u8], kind: Channel, current: &str) -> std::result::Result<Option<Offer>, ()> {
    let r: Release = serde_json::from_slice(bytes).map_err(|_| ())?;
    if r.draft || r.prerelease || kind == Channel::Store {
        return Err(());
    }
    let n = r
        .tag_name
        .strip_prefix("v1.")
        .ok_or(())?
        .parse::<u32>()
        .map_err(|_| ())?;
    if r.tag_name != format!("v1.{n}") {
        return Err(());
    }
    let installed = current
        .strip_prefix("1.0.")
        .ok_or(())?
        .parse::<u32>()
        .map_err(|_| ())?;
    if n <= installed {
        return Ok(None);
    }
    let suffix = if kind == Channel::Setup {
        "Setup.exe"
    } else {
        "portable-exe-windows-x64.zip"
    };
    let name = format!("PDFnorris-1.0.{n}-{suffix}");
    let asset = r.assets.into_iter().find(|a| a.name == name).ok_or(())?;
    let hash = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or(())?;
    if hash.len() != 64
        || !hash.bytes().all(|c| c.is_ascii_hexdigit())
        || !(1..=LIMIT).contains(&asset.size)
    {
        return Err(());
    }
    Ok(Some(Offer {
        tag: r.tag_name,
        asset,
    }))
}

#[cfg(windows)]
fn fetch(url: &str, file: &Path, limit: u64) -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let Some(root) = std::env::var_os("SystemRoot") else {
        return false;
    };
    Command::new(Path::new(&root).join("System32/curl.exe"))
        .creation_flags(0x08000000)
        .args([
            "-q",
            "--fail",
            "--silent",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-redirs",
            "4",
            "--connect-timeout",
            "8",
            "--max-time",
            if url == API { "15" } else { "180" },
            "--max-filesize",
            &limit.to_string(),
            "--output",
        ])
        .arg(file)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
#[cfg(not(windows))]
fn fetch(_: &str, _: &Path, _: u64) -> bool {
    false
}

enum State {
    Idle,
    Current,
    Available(Offer),
    Saved(PathBuf),
    Failed,
    Invalid,
}
fn check(kind: Channel) -> State {
    let Ok(f) = tempfile::NamedTempFile::new() else {
        return State::Failed;
    };
    if !fetch(API, f.path(), 1024 * 1024) {
        return State::Failed;
    }
    let mut bytes = Vec::new();
    if f.take(1024 * 1024 + 1).read_to_end(&mut bytes).is_err() || bytes.len() > 1024 * 1024 {
        return State::Invalid;
    }
    match parse(&bytes, kind, VERSION) {
        Ok(Some(o)) => State::Available(o),
        Ok(None) => State::Current,
        Err(()) => State::Invalid,
    }
}
fn digest_text(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::from("sha256:");
    for b in bytes {
        write!(&mut s, "{b:02x}").unwrap();
    }
    s
}
fn verified(path: &Path, asset: &Asset) -> bool {
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 32 * 1024];
    let mut size = 0u64;
    loop {
        let Ok(n) = f.read(&mut buffer) else {
            return false;
        };
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > asset.size {
            return false;
        }
        hash.update(&buffer[..n]);
    }
    if size != asset.size {
        return false;
    }
    asset
        .digest
        .as_ref()
        .is_some_and(|d| d.eq_ignore_ascii_case(&digest_text(&hash.finalize())))
}
fn download(offer: Offer, dir: PathBuf) -> State {
    let dest = dir.join(&offer.asset.name);
    let Ok(tmp) = tempfile::NamedTempFile::new_in(&dir) else {
        return State::Failed;
    };
    if dest.exists() || !fetch(&offer.url(), tmp.path(), offer.asset.size) {
        return State::Failed;
    }
    if !verified(tmp.path(), &offer.asset) {
        return State::Invalid;
    }
    // Keep the Windows Internet zone marker. Never execute a downloaded file.
    #[cfg(windows)]
    {
        let mut zone = tmp.path().as_os_str().to_owned();
        zone.push(":Zone.Identifier");
        if std::fs::write(zone, b"[ZoneTransfer]\r\nZoneId=3\r\n").is_err() {
            return State::Failed;
        }
    }
    if tmp.persist_noclobber(&dest).is_err() {
        return State::Failed;
    }
    State::Saved(dest)
}
#[derive(Default)]
pub(super) struct Updates {
    kind: Option<Channel>,
    state: Option<State>,
    job: Option<Receiver<State>>,
}
impl Updates {
    fn start(&mut self, ctx: &egui::Context, run: impl FnOnce() -> State + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.job = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(run());
            ctx.request_repaint();
        });
    }
    pub(super) fn card(&mut self, ui: &mut egui::Ui, locale: i18n::Locale) {
        use i18n::Locale::*;
        let lang = match locale {
            French => 0,
            English => 1,
            Spanish => 2,
            Italian => 3,
            German => 4,
        };

        let kind = *self.kind.get_or_insert_with(channel);
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Err(TryRecvError::Empty) => {}
                result => {
                    self.job = None;
                    self.state = Some(result.unwrap_or(State::Failed));
                }
            }
        }
        egui::Frame::new()
            .fill(Color32::from_rgb(248, 250, 254))
            .stroke(Stroke::new(1., Color32::from_rgb(208, 220, 236)))
            .corner_radius(12.)
            .inner_margin(12.)
            .show(ui, |ui| self.contents(ui, kind, lang));
        ui.add_space(10.);
    }
    fn contents(&mut self, ui: &mut egui::Ui, kind: Channel, lang: usize) {
        let tr = |s: [&'static str; 5]| s[lang];
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::new(4., 20.), egui::Sense::hover());
            ui.painter().rect_filled(r, 2., icons::ACCENT);
            ui.strong(tr([
                "À propos",
                "About",
                "Acerca de",
                "Informazioni",
                "Über",
            ]));
            ui.label(format!("PDFnorris  {VERSION}"));
            ui.small(match kind {
                Channel::Store => "Microsoft Store",
                Channel::Setup => "Windows",
                Channel::Portable => "Portable",
            });
        });
        ui.add_space(4.);
        let button = |ui: &mut egui::Ui, label: &str| {
            ui.add(
                egui::Button::new(egui::RichText::new(label).color(Color32::WHITE))
                    .fill(icons::INK)
                    .corner_radius(8.)
                    .min_size(Vec2::new(0., 32.)),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        };
        if kind == Channel::Store {
            if button(
                ui,
                tr([
                    "Ouvrir le Microsoft Store",
                    "Open Microsoft Store",
                    "Abrir Microsoft Store",
                    "Apri Microsoft Store",
                    "Microsoft Store öffnen",
                ]),
            ) {
                ui.ctx().open_url(egui::OpenUrl::new_tab(
                    "ms-windows-store://downloadsandupdates",
                ))
            }
            return;
        }
        if self.job.is_some() {
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.label(tr([
                    "Mise à jour en cours de vérification…",
                    "Checking update…",
                    "Verificando actualización…",
                    "Verifica aggiornamento…",
                    "Update wird geprüft…",
                ]));
            });
            return;
        }
        match self.state.as_ref().unwrap_or(&State::Idle) {
            State::Available(o) => {
                let o = o.clone();
                ui.horizontal_wrapped(|ui| {
                    ui.strong(&o.tag);
                    if button(
                        ui,
                        if kind == Channel::Setup {
                            tr([
                                "Télécharger l’installeur",
                                "Download installer",
                                "Descargar instalador",
                                "Scarica installer",
                                "Installer herunterladen",
                            ])
                        } else {
                            tr([
                                "Télécharger le ZIP",
                                "Download ZIP",
                                "Descargar ZIP",
                                "Scarica ZIP",
                                "ZIP herunterladen",
                            ])
                        },
                    ) && let Some(dir) = rfd::FileDialog::new().pick_folder()
                    {
                        let offer = o.clone();
                        self.start(ui.ctx(), move || download(offer, dir));
                    }
                    ui.hyperlink_to(
                        tr([
                            "Nouveautés",
                            "Release notes",
                            "Novedades",
                            "Novità",
                            "Neuerungen",
                        ]),
                        format!("{RELEASES}/tag/{}", o.tag),
                    );
                });
                return;
            }
            State::Current => {
                ui.label(tr([
                    "Votre version est à jour.",
                    "You’re up to date.",
                    "Versión al día.",
                    "Versione aggiornata.",
                    "Version ist aktuell.",
                ]));
            }
            State::Saved(p) => {
                ui.label(tr(["SHA-256 vérifié. Enregistrez vos PDF et fermez PDFnorris avant de lancer l’installeur ou d’extraire le ZIP.","SHA-256 verified. Save your PDFs and close PDFnorris before installing or extracting.","SHA-256 verificado. Guarda los PDF y cierra PDFnorris antes de instalar o extraer.","SHA-256 verificato. Salva i PDF e chiudi PDFnorris prima di installare o estrarre.","SHA-256 geprüft. Vor Installation oder Entpacken PDFs speichern und PDFnorris schließen."]));
                ui.label(p.display().to_string());
            }
            State::Invalid => {
                ui.label(tr([
                    "Version ou empreinte invalide. Installation annulée.",
                    "Invalid release or checksum.",
                    "Versión o huella no válida.",
                    "Versione o checksum non valido.",
                    "Version oder Prüfsumme ungültig.",
                ]));
            }
            State::Failed => {
                ui.label(tr(["Vérifiez la connexion et choisissez un dossier accessible sans fichier du même nom.","Check connectivity and use a writable folder without a duplicate file.","Comprueba la conexión y elige una carpeta sin duplicados.","Verifica la connessione e scegli una cartella senza duplicati.","Verbindung prüfen und Ordner ohne gleichnamige Datei wählen."]));
            }
            State::Idle => {}
        }
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                tr([
                    "Vérifier les mises à jour",
                    "Check for updates",
                    "Buscar actualizaciones",
                    "Cerca aggiornamenti",
                    "Nach Updates suchen",
                ]),
            ) {
                self.start(ui.ctx(), move || check(kind));
            }
            ui.hyperlink_to("GitHub", format!("{RELEASES}/latest"));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channels_and_numeric_versions() {
        let body = |tag: &str| {
            serde_json::to_vec(&serde_json::json!({"tag_name":tag,"draft":false,"prerelease":false,"assets":[{"name":"PDFnorris-1.0.10-Setup.exe","size":3,"digest":format!("sha256:{}","a".repeat(64))}]})).unwrap()
        };
        assert!(
            parse(&body("v1.10"), Channel::Setup, "1.0.9")
                .unwrap()
                .is_some()
        );
        for v in ["1.0.10", "1.0.11"] {
            assert!(parse(&body("v1.10"), Channel::Setup, v).unwrap().is_none());
        }
        for t in ["v1.10-beta", "v1.10/other", "v1.010"] {
            assert!(parse(&body(t), Channel::Setup, "1.0.9").is_err());
        }
        assert!(parse(&body("v1.10"), Channel::Portable, "1.0.9").is_err());
        assert!(parse(&body("v1.10"), Channel::Store, "1.0.9").is_err());
    }
    #[test]
    fn corrupted_download_never_passes() {
        let f = tempfile::NamedTempFile::new().unwrap();
        let a = Asset {
            name: String::new(),
            size: 3,
            digest: Some(digest_text(&Sha256::digest(b"abc"))),
        };
        for b in ["abc", "bad", "ab", "abcd"] {
            std::fs::write(f.path(), b).unwrap();
            assert_eq!(verified(f.path(), &a), b == "abc");
        }
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "Explicit online check of both GitHub packages, never runs them"]
    fn live_packages() {
        let f = tempfile::NamedTempFile::new().unwrap();
        assert!(fetch(API, f.path(), 1024 * 1024));
        let bytes = std::fs::read(f.path()).unwrap();
        let dir = tempfile::tempdir().unwrap();
        for kind in [Channel::Portable, Channel::Setup] {
            let o = parse(&bytes, kind, "1.0.0").unwrap().unwrap();
            println!("{} {}", o.tag, o.asset.name);
            let State::Saved(p) = download(o, dir.path().to_owned()) else {
                panic!("download failed")
            };
            let o = parse(&bytes, kind, "1.0.0").unwrap().unwrap();
            assert!(verified(&p, &o.asset));
            assert!(matches!(download(o, dir.path().to_owned()), State::Failed));
        }
    }
}
