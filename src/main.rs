mod backup;
mod identity;
mod pairing;
mod peer;
mod vault;

use eframe::egui;
use std::{path::PathBuf, sync::{mpsc, Arc, atomic::{AtomicBool, Ordering}}};
use zeroize::Zeroize;

#[derive(Default)]
struct HoneycombApp {
    backup_source: String,
    backup_repo: String,
    backup_passphrase: String,
    backup_confirm: String,
    backup_status: String,
    snapshots: Vec<backup::Snapshot>,
    selected_snapshot: usize,
    auto_running: bool,
    auto_stop: Option<Arc<AtomicBool>>,
    auto_rx: Option<mpsc::Receiver<String>>,
    auto_status: String,
    schedule_weekday: u32,
    schedule_hour: u32,
    schedule_minute: u32,
    device_status: String,
    device_id: String,
    peer_address: String,
    pair_bind_address: String,
    pairing_code: String,
    pairing_status: String,
    paired_peers: Vec<pairing::PeerInfo>,
    transfer_bind_address: String,
    transfer_status: String,
    transfer_rx: Option<mpsc::Receiver<String>>,
    current_page: String,
}

impl eframe::App for HoneycombApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.auto_rx {
            while let Ok(message) = rx.try_recv() { self.auto_status = message; }
        }
        let mut transfer_finished = None;
        if let Some(rx) = &self.transfer_rx {
            if let Ok(message) = rx.try_recv() { transfer_finished = Some(message); }
        }
        if let Some(message) = transfer_finished {
            self.transfer_status = message;
            self.transfer_rx = None;
        }
        if self.device_status.is_empty() {
            match identity::identity_status() {
                Ok(Some(info)) => { self.device_id = info.device_id; self.device_status = "Device identity is ready.".into(); }
                Ok(None) => self.device_status = "No device identity created yet.".into(),
                Err(e) => self.device_status = format!("Device identity status unavailable: {e:#}"),
            }
        }
        if self.current_page.is_empty() { self.current_page = "Home".into(); }

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("HONEYCOMB");
                ui.separator();
                ui.label("Your data. Your devices. Your people.");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("LOCAL-FIRST • PREVIEW");
                });
            });
        });
        egui::SidePanel::left("navigation").resizable(false).default_width(175.0).show(ctx, |ui| {
            ui.add_space(8.0);
            ui.heading("Your ecosphere");
            ui.add_space(10.0);
            for page in ["Home", "My Space", "People", "Files", "Settings"] {
                let selected = self.current_page == page;
                if ui.selectable_label(selected, page).clicked() { self.current_page = page.into(); }
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.separator();
                ui.small("Honeycomb is an early preview. Features marked planned are not implemented yet.");
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let current_page = self.current_page.clone();
            match current_page.as_str() {
                "Home" => {
                    ui.add_space(18.0);
                    ui.label(egui::RichText::new("YOUR PERSONAL SPACE").small().strong().color(egui::Color32::from_rgb(91, 123, 98)));
                    ui.add_space(6.0);
                    ui.heading(egui::RichText::new("Welcome home.").size(32.0).color(egui::Color32::from_rgb(35, 48, 39)));
                    ui.label(egui::RichText::new("A calmer place for your files, memories, and the people you trust.").size(16.0).color(egui::Color32::from_rgb(91, 101, 91)));
                    ui.add_space(22.0);

                    let backup_configured = !self.backup_source.trim().is_empty() && !self.backup_repo.trim().is_empty();
                    egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_rgb(238, 244, 237))
                        .rounding(egui::Rounding::same(12.0))
                        .inner_margin(egui::Margin::same(18.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new("A little peace of mind").size(19.0).strong());
                                    ui.add_space(4.0);
                                    if backup_configured {
                                        ui.label("Your backup folders are selected. Open Backup to create or restore a snapshot.");
                                    } else {
                                        ui.label("Start by choosing a folder you would like Honeycomb to protect.");
                                    }
                                    ui.add_space(10.0);
                                    if ui.button(egui::RichText::new(if backup_configured { "Go to my backups" } else { "Set up my first backup  →" }).strong()).clicked() {
                                        self.current_page = "Backup".into();
                                    }
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new("⌂").size(48.0).color(egui::Color32::from_rgb(91, 123, 98)));
                                });
                            });
                        });

                    ui.add_space(18.0);
                    ui.label(egui::RichText::new("YOUR HONEYCOMB").small().strong().color(egui::Color32::from_rgb(91, 123, 98)));
                    ui.add_space(8.0);
                    egui::Grid::new("home_overview").num_columns(2).spacing([12.0, 12.0]).show(ui, |ui| {
                        egui::Frame::group(ui.style())
                            .rounding(egui::Rounding::same(10.0))
                            .inner_margin(egui::Margin::same(14.0))
                            .show(ui, |ui| {
                                ui.set_min_width(245.0);
                                ui.heading("My backups");
                                ui.label(if backup_configured { "Folders selected" } else { "Not set up yet" });
                                ui.add_space(6.0);
                                if ui.small_button("Manage backups  →").clicked() { self.current_page = "Backup".into(); }
                            });
                        egui::Frame::group(ui.style())
                            .rounding(egui::Rounding::same(10.0))
                            .inner_margin(egui::Margin::same(14.0))
                            .show(ui, |ui| {
                                ui.set_min_width(245.0);
                                ui.heading("My devices");
                                ui.label(if self.device_id.is_empty() { "This device is not registered yet" } else { "This device has a local identity" });
                                ui.add_space(6.0);
                                if ui.small_button("Manage devices  →").clicked() { self.current_page = "My Network".into(); }
                            });
                        ui.end_row();
                    });
                    ui.add_space(18.0);
                    egui::Frame::group(ui.style())
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(14.0))
                        .show(ui, |ui| {
                            ui.heading("Built around you");
                            ui.label("Your files stay on your devices. Honeycomb is being built to let you create a trusted network with the people you choose.");
                            ui.add_space(5.0);
                            ui.weak("This is an early preview. Automatic peer replication and community features are not available yet.");
                        });
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                        ui.weak("Make yourself at home. You can find the detailed controls in each section.");
                    });
                }
                "My Space" => {
                    ui.add_space(12.0);
                    ui.heading(egui::RichText::new("My Space").size(29.0));
                    ui.label("The things that make your Honeycomb yours.");
                    ui.add_space(18.0);
                    egui::Grid::new("my_space_sections").num_columns(2).spacing([14.0, 14.0]).show(ui, |ui| {
                        for (name, description, destination) in [
                            ("Backups", "Protect folders and restore earlier snapshots.", "Backup"),
                            ("My devices", "Manage this device and trusted devices.", "My Network"),
                            ("Media", "Your personal music, photos, and video library.", "Media"),
                            ("Applications", "Optional tools and integrations.", "Applications"),
                        ] {
                            egui::Frame::group(ui.style())
                                .rounding(egui::Rounding::same(10.0))
                                .inner_margin(egui::Margin::same(16.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(245.0);
                                    ui.heading(name);
                                    ui.label(description);
                                    ui.add_space(8.0);
                                    if ui.button(format!("Open {name}  →")).clicked() {
                                        self.current_page = destination.into();
                                    }
                                    if destination == "Media" || destination == "My Network" { ui.add_space(2.0); }
                                });
                            if name == "My devices" { ui.end_row(); }
                        }
                    });
                    ui.add_space(12.0);
                    ui.weak("Some areas are still being built. Honeycomb will clearly identify what is available in each preview.");
                }
                "Backup" => {
                    ui.heading("Backup");
                    ui.label("Create encrypted local snapshots. This preview does not yet replicate backups to trusted peers.");
                    ui.add_space(8.0);
                    ui.group(|ui| {
                        ui.heading("Protect a folder");
                        ui.horizontal(|ui| {
                            ui.label("Folder to protect");
                            ui.text_edit_singleline(&mut self.backup_source);
                            if ui.button("Browse…").clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() { self.backup_source = path.to_string_lossy().to_string(); }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Backup repository");
                            ui.text_edit_singleline(&mut self.backup_repo);
                            if ui.button("Browse…").clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() { self.backup_repo = path.to_string_lossy().to_string(); }
                            }
                        });
                        ui.label("Backup passphrase (minimum 12 characters)");
                        ui.add(egui::TextEdit::singleline(&mut self.backup_passphrase).password(true));
                        ui.label("Confirm passphrase");
                        ui.add(egui::TextEdit::singleline(&mut self.backup_confirm).password(true));
                        ui.horizontal(|ui| {
                            if ui.button("Create snapshot now").clicked() { self.create_snapshot(); }
                            if ui.button("Refresh history").clicked() { self.refresh_snapshots(); }
                        });
                        if !self.backup_status.is_empty() { ui.label(&self.backup_status); }
                    });
                    ui.add_space(10.0);
                    ui.group(|ui| {
                        ui.heading("Snapshot history");
                        ui.label(format!("{} snapshot(s) loaded", self.snapshots.len()));
                        if !self.snapshots.is_empty() {
                            let labels: Vec<String> = self.snapshots.iter().map(|s| format!("{} — {} file(s)", s.id, s.files.len())).collect();
                            self.selected_snapshot = self.selected_snapshot.min(labels.len()-1);
                            egui::ComboBox::from_label("Choose snapshot").selected_text(&labels[self.selected_snapshot]).show_ui(ui, |ui| {
                                for (i,label) in labels.iter().enumerate() { ui.selectable_value(&mut self.selected_snapshot,i,label); }
                            });
                            if ui.button("Restore selected snapshot").clicked() { self.restore_selected(); }
                        }
                    });
                    ui.add_space(8.0);
                    ui.group(|ui| {
                        ui.heading("Weekly automatic backup");
                        ui.label("Runs using this computer's local time. Keep Honeycomb open for the scheduled run.");
                        egui::ComboBox::from_label("Day")
                            .selected_text(["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][self.schedule_weekday.min(6) as usize])
                            .show_ui(ui, |ui| {
                                for (day, name) in ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"].iter().enumerate() {
                                    ui.selectable_value(&mut self.schedule_weekday, day as u32, *name);
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.label("Time");
                            ui.add(egui::DragValue::new(&mut self.schedule_hour).clamp_range(0..=23).suffix(" h"));
                            ui.add(egui::DragValue::new(&mut self.schedule_minute).clamp_range(0..=59).suffix(" min"));
                        });
                        if ui.button(if self.auto_running { "Stop weekly backup" } else { "Start weekly backup" }).clicked() {
                            if self.auto_running { self.stop_automatic_backup(); } else { self.start_automatic_backup(); }
                        }
                        if !self.auto_status.is_empty() { ui.label(&self.auto_status); }
                    });
                    ui.weak("This scheduler retries temporary failures while Honeycomb remains open. It does not yet replicate snapshots to trusted peers.");
                }
                "My Network" => {
                    ui.heading("My Network");
                    ui.label(&self.device_status);
                    if !self.device_id.is_empty() { ui.label(format!("Device ID: {}", self.device_id)); }
                    if self.device_id.is_empty() {
                        ui.label("Device passphrase");
                        ui.add(egui::TextEdit::singleline(&mut self.backup_passphrase).password(true));
                        if ui.button("Create device identity").clicked() {
                            if self.backup_passphrase.len() < 12 { self.device_status = "Use a passphrase of at least 12 characters.".into(); }
                            else {
                                match identity::create(&self.backup_passphrase) {
                                    Ok(info) => { self.device_id = info.device_id; self.device_status = "Device identity created and encrypted locally.".into(); }
                                    Err(e) => self.device_status = format!("Could not create identity: {e:#}"),
                                }
                                self.backup_passphrase.zeroize();
                            }
                        }
                    }
                    ui.separator();
                    ui.heading("Trusted device pairing");
                    ui.label("Both devices must be running Honeycomb and reachable over the network.");
                    ui.horizontal(|ui| {
                        ui.label("One-time pairing code");
                        ui.text_edit_singleline(&mut self.pairing_code);
                        if ui.button("Generate").clicked() { self.pairing_code = pairing::generate_pairing_code(); self.pairing_status = "Share this code with the other device.".into(); }
                    });
                    ui.horizontal(|ui| { ui.label("Peer address"); ui.text_edit_singleline(&mut self.peer_address); });
                    ui.horizontal(|ui| { ui.label("Listen address"); ui.text_edit_singleline(&mut self.pair_bind_address); });
                    ui.horizontal(|ui| {
                        if ui.button("Pair with peer").clicked() {
                            if self.pairing_code.trim().len() < 8 { self.pairing_status = "Pairing code must be at least 8 characters.".into(); }
                            else if self.peer_address.trim().is_empty() { self.pairing_status = "Enter peer address, e.g. 192.168.1.20:45820.".into(); }
                            else if self.backup_passphrase.len() < 12 { self.pairing_status = "Enter the device passphrase first.".into(); }
                            else {
                                match pairing::pair_with_peer(&self.peer_address, &self.backup_passphrase, &self.pairing_code) {
                                    Ok(peer) => self.pairing_status = format!("Paired with device {}.", peer.device_id),
                                    Err(e) => self.pairing_status = format!("Pairing failed: {e:#}"),
                                }
                                self.backup_passphrase.zeroize(); self.refresh_peers();
                            }
                        }
                        if ui.button("Accept pairing").clicked() {
                            if self.pairing_code.trim().len() < 8 { self.pairing_status = "Enter the same pairing code.".into(); }
                            else if self.backup_passphrase.len() < 12 { self.pairing_status = "Enter the device passphrase first.".into(); }
                            else {
                                match pairing::accept_pairing(&self.pair_bind_address, &self.backup_passphrase, &self.pairing_code) {
                                    Ok(peer) => self.pairing_status = format!("Paired with device {}.", peer.device_id),
                                    Err(e) => self.pairing_status = format!("Pairing failed: {e:#}"),
                                }
                                self.backup_passphrase.zeroize(); self.refresh_peers();
                            }
                        }
                    });
                    if !self.pairing_status.is_empty() { ui.label(&self.pairing_status); }
                    if self.paired_peers.is_empty() { ui.weak("No trusted devices paired yet."); }
                    for peer in &self.paired_peers { ui.label(format!("{} • {}", peer.device_id, peer.address)); }
                    ui.separator();
                    ui.heading("Encrypted backup transfer (experimental)");
                    ui.label("Send an existing .hny encrypted file to a trusted peer, or receive one. This is a one-time file transfer, not automatic backup replication.");
                    ui.horizontal(|ui| {
                        ui.label("Receive on");
                        ui.text_edit_singleline(&mut self.transfer_bind_address);
                        if ui.button("Start receiving").clicked() {
                            if self.transfer_rx.is_some() {
                                self.transfer_status = "A receive operation is already running.".into();
                            } else if self.transfer_bind_address.trim().is_empty() {
                                self.transfer_status = "Enter a listen address such as 0.0.0.0:45821.".into();
                            } else if let Some(output) = rfd::FileDialog::new().set_file_name("received-backup.hny").save_file() {
                                let bind = self.transfer_bind_address.clone();
                                let (tx, rx) = mpsc::channel();
                                self.transfer_rx = Some(rx);
                                self.transfer_status = format!("Listening on {}. Have the sending device connect now.", bind);
                                std::thread::spawn(move || {
                                    let result = peer::receive_one(&bind, &output).map(|_| format!("Encrypted file received: {}", output.display())).unwrap_or_else(|e| format!("Receive failed: {e:#}"));
                                    let _ = tx.send(result);
                                });
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Choose and send encrypted file…").clicked() {
                            if self.peer_address.trim().is_empty() {
                                self.transfer_status = "Enter the receiving device address in the Peer address field above.".into();
                            } else if let Some(input) = rfd::FileDialog::new().add_filter("Honeycomb encrypted file", &["hny"]).pick_file() {
                                match peer::send_encrypted_file(&input, &self.peer_address) {
                                    Ok(()) => self.transfer_status = format!("Encrypted file sent to {}.", self.peer_address),
                                    Err(e) => self.transfer_status = format!("Send failed: {e:#}"),
                                }
                            }
                        }
                    });
                    if !self.transfer_status.is_empty() { ui.label(&self.transfer_status); }
                    ui.weak("Experimental: this transfer sends only encrypted containers and does not yet manage storage quotas, manifests, retries, version sync, or verified replica counts.");
                }
                "Media" => {
                    ui.heading("Media");
                    ui.label("Personal media library and local playback are planned.");
                    ui.label("Jellyfin is being considered as an optional open-source media-server integration.");
                    ui.weak("No streaming-service integration or media player is included in this preview.");
                }
                "People" | "Connections" => {
                    ui.heading("People");
                    ui.label("Every Honeycomb installation is intended to have its own personal community space.");
                    ui.weak("Profiles, posts, comments, groups, discovery, and messaging are planned and are not functional in this preview.");
                }
                "Files" => {
                    ui.heading("Files");
                    ui.label("A unified Honeycomb file browser and optional sharing controls are planned.");
                    ui.weak("For now, select a folder in Backup to protect it with an encrypted local snapshot.");
                }
                "Applications" => {
                    ui.heading("Applications");
                    ui.label("A modular area for optional freeware applications and integrations.");
                    ui.weak("The add-on system is not implemented yet.");
                }
                "Settings" => {
                    ui.heading("Settings");
                    ui.label("Keep the everyday experience simple. Detailed controls live here when you need them.");
                    ui.add_space(10.0);
                    if ui.button("Backup and schedule settings  →").clicked() { self.current_page = "Backup".into(); }
                    if ui.button("Devices and trusted connections  →").clicked() { self.current_page = "My Network".into(); }
                    ui.separator();
                    ui.label("Device identity and pairing are currently managed in My Space → My devices.");
                    ui.label("More preferences, storage controls, and privacy options will be added here as they become functional.");
                    ui.weak("Security note: this preview has not undergone an independent security audit.");
                }
                _ => { self.current_page = "Home".into(); }
            }
        });
        if self.auto_running { ctx.request_repaint_after(std::time::Duration::from_millis(500)); }
    }
}

impl HoneycombApp {
    fn refresh_peers(&mut self) {
        match pairing::list_peers() {
            Ok(peers) => self.paired_peers = peers,
            Err(e) => self.pairing_status = format!("Could not load trusted devices: {e:#}"),
        }
    }

    fn validate_backup_inputs(&self) -> Result<(PathBuf, PathBuf), String> {
        let source = PathBuf::from(self.backup_source.trim());
        let repo = PathBuf::from(self.backup_repo.trim());
        if self.backup_source.trim().is_empty() || self.backup_repo.trim().is_empty() {
            return Err("Choose both the folder to protect and the Honeycomb repository.".into());
        }
        if !source.is_dir() {
            return Err("The folder to protect does not exist.".into());
        }
        if let Err(error) = backup::validate_backup_locations(&source, &repo) {
            return Err(format!("{error:#}"));
        }
        if self.backup_passphrase.len() < 12 {
            return Err("Use a backup passphrase of at least 12 characters.".into());
        }
        if self.backup_passphrase != self.backup_confirm {
            return Err("The backup passphrases do not match.".into());
        }
        Ok((source, repo))
    }

    fn create_snapshot(&mut self) {
        let (source, repo) = match self.validate_backup_inputs() {
            Ok(v) => v,
            Err(e) => { self.backup_status = e; return; }
        };
        match backup::create_snapshot(&source, &repo, &self.backup_passphrase) {
            Ok((snapshot, summary)) => {
                self.backup_status = format!(
                    "Snapshot {} created. {} files scanned, {} encrypted, {} unchanged/reused.",
                    snapshot.id, summary.scanned, summary.encrypted, summary.reused
                );
                self.refresh_snapshots();
            }
            Err(e) => self.backup_status = format!("Backup failed: {e:#}"),
        }
        self.backup_passphrase.zeroize();
        self.backup_confirm.zeroize();
    }

    fn refresh_snapshots(&mut self) {
        let repo = PathBuf::from(self.backup_repo.trim());
        if repo.as_os_str().is_empty() || self.backup_passphrase.len() < 12 {
            self.backup_status = "Enter the repository and backup passphrase to refresh snapshots.".into();
            return;
        }
        match backup::list_snapshots(&repo, &self.backup_passphrase) {
            Ok(items) => {
                self.snapshots = items;
                self.selected_snapshot = self.snapshots.len().saturating_sub(1);
                self.backup_status = format!("Loaded {} snapshot(s).", self.snapshots.len());
            }
            Err(e) => self.backup_status = format!("Could not unlock snapshots: {e:#}"),
        }
        self.backup_passphrase.zeroize();
    }

    fn restore_selected(&mut self) {
        let repo = PathBuf::from(self.backup_repo.trim());
        if repo.as_os_str().is_empty() || self.snapshots.is_empty() {
            self.backup_status = "Load a snapshot first.".into();
            return;
        }
        if self.backup_passphrase.len() < 12 {
            self.backup_status = "Enter the backup passphrase first.".into();
            return;
        }
        let Some(destination) = rfd::FileDialog::new().pick_folder() else {
            self.backup_status = "Restore cancelled.".into();
            return;
        };
        let snapshot_id = self.snapshots[self.selected_snapshot].id.clone();
        match backup::restore_snapshot(&repo, &destination, &self.backup_passphrase, &snapshot_id) {
            Ok(count) => self.backup_status = format!("Restored {} file(s) from snapshot {}.", count, snapshot_id),
            Err(e) => self.backup_status = format!("Restore failed: {e:#}"),
        }
        self.backup_passphrase.zeroize();
    }

    fn start_automatic_backup(&mut self) {
        let (source, repo) = match self.validate_backup_inputs() {
            Ok(v) => v,
            Err(e) => { self.backup_status = e; return; }
        };
        let passphrase = self.backup_passphrase.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        backup::start_weekly_backup(source, repo, passphrase, self.schedule_weekday, self.schedule_hour, self.schedule_minute, stop.clone(), tx);
        self.auto_stop = Some(stop);
        self.auto_rx = Some(rx);
        self.auto_running = true;
        self.auto_status = "Automatic backup is running.".into();
        self.backup_passphrase.zeroize();
        self.backup_confirm.zeroize();
    }

    fn stop_automatic_backup(&mut self) {
        if let Some(stop) = &self.auto_stop {
            stop.store(true, Ordering::Relaxed);
        }
        self.auto_stop = None;
        self.auto_rx = None;
        self.auto_running = false;
        self.auto_status = "Automatic backup stopped.".into();
    }
}

impl Drop for HoneycombApp {
    fn drop(&mut self) {
        if let Some(stop) = &self.auto_stop {
            stop.store(true, Ordering::Relaxed);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([820.0, 900.0])
            .with_min_inner_size([680.0, 700.0])
            .with_title("Honeycomb"),
        ..Default::default()
    };
    eframe::run_native(
        "Honeycomb",
        options,
        Box::new(|_cc| Box::<HoneycombApp>::default()),
    )
}
