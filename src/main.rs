mod backup;
mod identity;
mod pairing;
mod peer;
mod storage;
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
    pair_peer_address: String,
    pair_bind_address: String,
    pairing_code: String,
    pairing_status: String,
    paired_peers: Vec<pairing::PeerInfo>,
    selected_peer_id: String,
    peer_nickname: String,
    storage_destination: String,
    storage_status: String,
    pairing_rx: Option<mpsc::Receiver<Result<pairing::PeerInfo, String>>>,
    pairing_running: bool,
    backup_folder_summary: String,
    transfer_bind_address: String,
    transfer_status: String,
    transfer_rx: Option<mpsc::Receiver<String>>,
    current_page: String,
}

impl eframe::App for HoneycombApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let pairing_finished = self.pairing_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(result) = pairing_finished {
            self.pairing_rx = None;
            self.pairing_running = false;
            match result {
                Ok(peer) => {
                    self.selected_peer_id = peer.device_id.clone();
                    self.peer_nickname = peer.nickname.clone();
                    if let Some(address) = suggested_transfer_address(&peer.address) {
                        self.peer_address = address;
                    }
                    self.pairing_status = "Connected securely. The backup address has been filled in automatically. Give this device a friendly name below.".into();
                    self.refresh_peers();
                }
                Err(message) => self.pairing_status = format!("Pairing failed: {message}"),
            }
        }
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
                ui.heading(egui::RichText::new("honeycomb").size(24.0).strong().color(egui::Color32::from_rgb(47, 83, 62)));
                ui.separator();
                if self.current_page != "Home" && ui.button("⌂  Home").clicked() {
                    self.current_page = "Home".into();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⚙  Settings").clicked() { self.current_page = "Settings".into(); }
                    ui.label(egui::RichText::new("YOUR DIGITAL HOME").small().strong().color(egui::Color32::from_rgb(100, 119, 103)));
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let current_page = self.current_page.clone();
            match current_page.as_str() {
                "Home" => {
                    ui.add_space(24.0);
                    ui.label(egui::RichText::new("WELCOME TO HONEYCOMB").small().strong().color(egui::Color32::from_rgb(94, 128, 100)));
                    ui.add_space(5.0);
                    ui.heading(egui::RichText::new("Welcome to your world.").size(36.0).strong().color(egui::Color32::from_rgb(39, 59, 46)));
                    ui.label(egui::RichText::new("Your people. Your memories. Your digital home.").size(17.0).color(egui::Color32::from_rgb(105, 116, 105)));
                    ui.add_space(25.0);

                    let tiles = [
                        ("⌂", "My Space", "Everything that's yours.", egui::Color32::from_rgb(218, 178, 112), "My Space"),
                        ("♡", "My People", "Friends, family and community.", egui::Color32::from_rgb(225, 187, 171), "People"),
                        ("▤", "My Files", "Your digital belongings.", egui::Color32::from_rgb(174, 199, 218), "Files"),
                        ("✧", "My Protection", "Keep what matters safe.", egui::Color32::from_rgb(193, 211, 157), "Backup"),
                        ("♫", "My Media", "Music, movies and memories.", egui::Color32::from_rgb(204, 184, 218), "Media"),
                        ("✿", "My World", "Discover tools and possibilities.", egui::Color32::from_rgb(226, 211, 164), "Applications"),
                    ];
                    let gap = 14.0;
                    let tile_width = ((ui.available_width() - gap * 2.0) / 3.0).max(150.0);
                    egui::Grid::new("honeycomb_home_tiles")
                        .num_columns(3)
                        .spacing([gap, gap])
                        .show(ui, |ui| {
                            for (index, (symbol, title, description, fill, destination)) in tiles.iter().enumerate() {
                                let label = egui::RichText::new(format!("{symbol}\n{title}\n{description}"))
                                    .size(16.0).strong().color(egui::Color32::from_rgb(43, 54, 44));
                                let response = ui.add_sized(
                                    [tile_width, 142.0],
                                    egui::Button::new(label)
                                        .fill(*fill)
                                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(70, 80, 65, 35)))
                                        .rounding(egui::Rounding::same(16.0))
                                );
                                if response.clicked() { self.current_page = (*destination).into(); }
                                if index % 3 == 2 { ui.end_row(); }
                            }
                        });
                    ui.add_space(18.0);
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(238, 242, 234))
                        .rounding(egui::Rounding::same(14.0))
                        .inner_margin(egui::Margin::symmetric(18.0, 13.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("⌘").size(25.0).color(egui::Color32::from_rgb(79, 112, 83)));
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new("A space that belongs to you").strong().size(16.0));
                                    ui.label("Build your own corner of Honeycomb, then invite the people you trust.");
                                });
                            });
                        });
                    ui.add_space(10.0);
                    ui.weak("Honeycomb is an early preview. Some destinations are still being built.");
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
                                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                    self.backup_source = path.to_string_lossy().to_string();
                                    self.refresh_backup_estimate();
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Backup repository");
                            ui.text_edit_singleline(&mut self.backup_repo);
                            if ui.button("Browse…").clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() { self.backup_repo = path.to_string_lossy().to_string(); }
                            }
                        });
                        if ui.button("Check full backup size").clicked() { self.refresh_backup_estimate(); }
                        if !self.backup_folder_summary.is_empty() {
                            egui::Frame::group(ui.style()).rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::same(10.0)).show(ui, |ui| {
                                    ui.label(egui::RichText::new(&self.backup_folder_summary).strong());
                                    ui.weak("This is the space needed for the first complete copy, before small encryption and manifest overhead. Later snapshots reuse unchanged files.");
                                });
                        }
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
                            let labels: Vec<String> = self.snapshots.iter().map(|s| { let bytes: u64 = s.files.iter().map(|f| f.size).sum(); format!("{} — {} files · {}", s.id, s.files.len(), format_bytes(bytes)) }).collect();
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
                    ui.heading("INVITE A FRIEND");
                    ui.label("Do these steps on the computer that will receive the connection.");
                    ui.label("1. Invitation code — generate this and send it privately to your friend.");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.pairing_code)
                            .desired_width(260.0)
                            .hint_text("Click Generate invitation code"));
                        if ui.button("Generate invitation code").clicked() {
                            self.pairing_code = pairing::generate_pairing_code();
                            self.pairing_status = "Code created. Copy it and send it privately to your friend.".into();
                        }
                        if !self.pairing_code.is_empty() && ui.button("Copy code").clicked() {
                            ui.output_mut(|output| output.copied_text = self.pairing_code.clone());
                            self.pairing_status = "Code copied. Send it privately to your friend.".into();
                        }
                    });
                    ui.label("2. Local listening address — leave this technical setting unchanged:");
                    ui.add(egui::TextEdit::singleline(&mut self.pair_bind_address)
                        .desired_width(220.0)
                        .hint_text("0.0.0.0:45820"));
                    ui.label("3. Click below and keep Honeycomb open while your friend connects.");
                    if ui.button(if self.pairing_running { "Waiting for your friend…" } else { "Start waiting for friend" }).clicked() {
                        self.start_pairing(true);
                    }

                    ui.separator();
                    ui.heading("JOIN A FRIEND");
                    ui.label("Do these steps on the computer that starts the connection.");
                    ui.label("1. Friend's invitation code — paste the code they sent you:");
                    ui.add(egui::TextEdit::singleline(&mut self.pairing_code)
                        .desired_width(320.0)
                        .hint_text("Paste invitation code here"));
                    ui.label("2. Friend's PUBLIC internet address — enter the address they give you, including :45820:");
                    ui.add(egui::TextEdit::singleline(&mut self.pair_peer_address)
                        .desired_width(320.0)
                        .hint_text("Public IP or hostname:45820"));
                    ui.label("Do not enter the invitation code in the address field. An address beginning 192.168., 10., or 172.16–31. is usually private and will not work across locations.");
                    ui.label("3. Click Connect. Your friend must already be waiting, and their router must forward TCP port 45820 to their computer.");
                    if ui.button(if self.pairing_running { "Connecting…" } else { "Connect to friend's Honeycomb" }).clicked() {
                        self.start_pairing(false);
                    }
                    ui.weak("Remote-connection limitation: this preview uses direct TCP. It does not yet include automatic NAT traversal or a relay. If the host is behind carrier-grade NAT, or cannot configure port forwarding, a direct connection may be impossible. Both devices need TCP ports 45820 (pairing) and 45821 (backup transfer) reachable for the respective receiving steps.");
                    if !self.pairing_status.is_empty() { ui.label(&self.pairing_status); }

                    ui.separator();
                    ui.heading("Trusted devices");
                    ui.label("Pairing is required on both computers before either can send a backup.");
                    egui::Frame::group(ui.style()).rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(12.0)).show(ui, |ui| {
                            ui.heading("Set up storage for a friend");
                            ui.label("Before sending a complete copy, check the size of the folder you protect. The receiving friend chooses a folder on their own computer with at least this much free space.");
                            let source = PathBuf::from(self.backup_source.trim());
                            match backup::folder_stats(&source) {
                                Ok(stats) => {
                                    ui.label(egui::RichText::new(format!("Complete first copy: {} files · {}", stats.files, format_bytes(stats.bytes))).strong());
                                    ui.weak("Allow a little extra room for encryption metadata and future changes. This size is measured from your selected source folder.");
                                }
                                Err(_) => { ui.label("Choose a folder on the Backup page to calculate the complete copy size."); }
                            }
                            if ui.button("Open backup setup").clicked() { self.current_page = "Backup".into(); }
                        });
                    ui.horizontal(|ui| {
                        if ui.button("Refresh trusted devices").clicked() { self.refresh_peers(); }
                        ui.label(format!("{} trusted device(s)", self.paired_peers.len()));
                    });
                    let mut peer_selection_changed = false;
                    egui::ComboBox::from_label("Choose trusted person / device")
                        .selected_text(self.paired_peers.iter().find(|p| p.device_id == self.selected_peer_id)
                            .map(|p| if p.nickname.trim().is_empty() { format!("Device {}", &p.device_id[..8.min(p.device_id.len())]) } else { p.nickname.clone() })
                            .unwrap_or_else(|| "Select a paired device".to_owned()))
                        .show_ui(ui, |ui| {
                            for peer in &self.paired_peers {
                                let label = if peer.nickname.trim().is_empty() { format!("Device {}", &peer.device_id[..8.min(peer.device_id.len())]) } else { peer.nickname.clone() };
                                if ui.selectable_value(&mut self.selected_peer_id, peer.device_id.clone(), label).clicked() { peer_selection_changed = true; }
                            }
                        });
                    if peer_selection_changed {
                        if let Some(peer) = self.paired_peers.iter().find(|p| p.device_id == self.selected_peer_id) {
                            self.peer_nickname = peer.nickname.clone();
                            if let Some(address) = suggested_transfer_address(&peer.address) {
                                self.peer_address = address;
                            }
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label("Friendly name");
                        ui.text_edit_singleline(&mut self.peer_nickname);
                        if ui.button("Save name").clicked() { self.save_selected_peer_name(); }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Peer address");
                        ui.add(egui::TextEdit::singleline(&mut self.peer_address).hint_text("192.168.1.25:45821"));
                    });
                    ui.label("Use the receiving computer's reachable address, for example 192.168.1.25:45821.");

                    ui.separator();
                    ui.heading("Friend storage allocation");
                    ui.label("Set this up when you add a friend. Their computer stores the encrypted copy in the folder selected here.");
                    let source_stats = backup::folder_stats(&PathBuf::from(self.backup_source.trim()));
                    if let Ok(stats) = source_stats {
                        let base = stats.bytes.saturating_add((stats.files as u64).saturating_mul(128)).saturating_add(1024 * 1024);
                        let allocation = base.saturating_add(base / 4);
                        ui.label(egui::RichText::new(format!("Suggested allocation: {} (complete first copy plus 25% growth room)", format_bytes(allocation))).strong());
                        ui.label("Select a folder on the computer that will STORE this friend's encrypted backup. Keep at least 1 GiB additional free space.");
                        if ui.button("Choose storage folder and reserve capacity").clicked() {
                            if self.selected_peer_id.is_empty() {
                                self.storage_status = "Pair with and select a friend first.".into();
                            } else if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                match storage::configure(&folder, &self.selected_peer_id, allocation) {
                                    Ok(reservation) => {
                                        self.storage_destination = reservation.destination.clone();
                                        self.storage_status = format!("Allocation saved for this friend: {} at {}", format_bytes(reservation.reserved_bytes), reservation.destination);
                                    }
                                    Err(error) => self.storage_status = format!("Could not allocate storage: {error:#}"),
                                }
                            }
                        }
                    } else {
                        ui.label("Choose your protected source folder on the Backup page first to calculate the friend's allocation.");
                    }
                    if !self.storage_destination.is_empty() {
                        ui.weak(format!("Storage location: {}", self.storage_destination));
                    }
                    if !self.storage_status.is_empty() { ui.label(&self.storage_status); }

                    ui.separator();
                    ui.heading("Send an encrypted backup copy");
                    ui.label("Choose the Honeycomb backup repository you created on the Backup page. Its encrypted files and manifest are sent; your backup passphrase is not.");
                    ui.horizontal(|ui| {
                        ui.label("Backup repository");
                        ui.text_edit_singleline(&mut self.backup_repo);
                        if ui.button("Browse…").clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                self.backup_repo = path.to_string_lossy().to_string();
                            }
                        }
                    });
                    if ui.button("Estimate backup transfer size").clicked() {
                        self.backup_folder_summary = match backup::folder_stats(&PathBuf::from(self.backup_repo.trim())) {
                            Ok(stats) => format!("Ready to send: {} encrypted files and metadata files · {}", stats.files, format_bytes(stats.bytes)),
                            Err(error) => format!("Could not measure this backup folder: {error:#}"),
                        };
                    }
                    if !self.backup_folder_summary.is_empty() { ui.label(&self.backup_folder_summary); }
                    ui.label("This computer's device passphrase");
                    ui.add(egui::TextEdit::singleline(&mut self.backup_passphrase).password(true));
                    if ui.button("Send backup copy to selected device").clicked() {
                        if self.transfer_rx.is_some() {
                            self.transfer_status = "A peer transfer is already running.".into();
                        } else if self.selected_peer_id.is_empty() {
                            self.transfer_status = "Choose a trusted device first.".into();
                        } else if self.peer_address.trim().is_empty() {
                            self.transfer_status = "Enter the receiving computer's address and port.".into();
                        } else if !PathBuf::from(self.backup_repo.trim()).join("manifest.hny").is_file() {
                            self.transfer_status = "Choose a Honeycomb backup repository containing manifest.hny.".into();
                        } else if self.backup_passphrase.len() < 12 {
                            self.transfer_status = "Enter the passphrase that unlocks this device identity.".into();
                        } else {
                            let repository = PathBuf::from(self.backup_repo.trim());
                            let address = self.peer_address.clone();
                            let peer_id = self.selected_peer_id.clone();
                            let mut passphrase = std::mem::take(&mut self.backup_passphrase);
                            let (tx, rx) = mpsc::channel();
                            self.transfer_rx = Some(rx);
                            self.transfer_status = "Connecting securely and sending encrypted backup files…".into();
                            std::thread::spawn(move || {
                                let result = peer::send_backup_repository(&repository, &address, &peer_id, &passphrase)
                                    .map(|_| "Backup copy sent and acknowledged by the trusted device.".to_owned())
                                    .unwrap_or_else(|e| format!("Backup transfer failed: {e:#}"));
                                passphrase.zeroize();
                                let _ = tx.send(result);
                            });
                        }
                    }

                    ui.separator();
                    ui.heading("Receive an encrypted backup copy");
                    ui.label("Honeycomb receives only from a trusted friend with a saved storage allocation. Choose that allocation's folder above before waiting for a backup.");
                    ui.horizontal(|ui| {
                        ui.label("Listen on");
                        ui.add(egui::TextEdit::singleline(&mut self.transfer_bind_address).hint_text("0.0.0.0:45821"));
                    });
                    ui.label("Default LAN listener: 0.0.0.0:45821. Allow Honeycomb on private networks only if Windows Firewall asks.");
                    ui.label("This computer's device passphrase");
                    ui.add(egui::TextEdit::singleline(&mut self.backup_passphrase).password(true));
                    if ui.button("Wait for allocated encrypted backup").clicked() {
                        if self.transfer_rx.is_some() {
                            self.transfer_status = "A peer transfer is already running.".into();
                        } else if self.selected_peer_id.is_empty() {
                            self.transfer_status = "Select the friend whose storage allocation you configured.".into();
                        } else if self.storage_destination.is_empty() {
                            self.transfer_status = "Set up this friend's storage allocation before receiving a backup.".into();
                        } else if self.backup_passphrase.len() < 12 {
                            self.transfer_status = "Enter the passphrase that unlocks this device identity.".into();
                        } else {
                            let destination = PathBuf::from(self.storage_destination.trim());
                            let bind = if self.transfer_bind_address.trim().is_empty() { "0.0.0.0:45821".to_owned() } else { self.transfer_bind_address.trim().to_owned() };
                            let mut passphrase = std::mem::take(&mut self.backup_passphrase);
                            let (tx, rx) = mpsc::channel();
                            self.transfer_rx = Some(rx);
                            self.transfer_status = format!("Waiting for the selected friend on {bind}… Keep Honeycomb open.");
                            std::thread::spawn(move || {
                                let result = peer::receive_backup_repository(&bind, &destination, &passphrase)
                                    .map(|path| match backup::folder_stats(&path) {
                                        Ok(stats) => format!("Backup received and verified: {} files · {} stored at {}", stats.files, format_bytes(stats.bytes), path.display()),
                                        Err(_) => format!("Backup received and verified at {}", path.display()),
                                    })
                                    .unwrap_or_else(|e| format!("Receiving backup failed: {e:#}"));
                                passphrase.zeroize();
                                let _ = tx.send(result);
                            });
                        }
                    }
                    if !self.transfer_status.is_empty() { ui.label(&self.transfer_status); }
                    ui.weak("Preview limits: one transfer at a time, 20 GiB per repository. Both devices must already trust each other. This does not yet schedule recurring peer replication or maintain three copies automatically. Keep separate backups; this prototype has not had an independent security audit.");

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

fn suggested_transfer_address(address: &str) -> Option<String> {
    let mut socket: std::net::SocketAddr = address.parse().ok()?;
    socket.set_port(45821);
    Some(socket.to_string())
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let value = bytes as f64;
    if bytes < 1024 { format!("{bytes} B") }
    else if value < KB * KB { format!("{:.1} KB", value / KB) }
    else if value < KB * KB * KB { format!("{:.2} MB", value / (KB * KB)) }
    else { format!("{:.2} GB", value / (KB * KB * KB)) }
}

impl HoneycombApp {
    fn start_pairing(&mut self, accept: bool) {
        if self.pairing_running {
            self.pairing_status = "A pairing attempt is already running.".into();
            return;
        }
        if self.pairing_code.trim().len() < 8 {
            self.pairing_status = "Generate or enter the same invitation code on both computers.".into();
            return;
        }
        if self.backup_passphrase.len() < 12 {
            self.pairing_status = "Enter this computer's device passphrase.".into();
            return;
        }
        if !accept && self.pair_peer_address.trim().is_empty() {
            self.pairing_status = "Enter the other computer's address and invitation port.".into();
            return;
        }
        let bind = if self.pair_bind_address.trim().is_empty() { "0.0.0.0:45820".to_owned() } else { self.pair_bind_address.trim().to_owned() };
        let address = self.pair_peer_address.trim().to_owned();
        let code = self.pairing_code.trim().to_owned();
        let mut passphrase = std::mem::take(&mut self.backup_passphrase);
        let (tx, rx) = mpsc::channel();
        self.pairing_rx = Some(rx);
        self.pairing_running = true;
        self.pairing_status = if accept { format!("Waiting for the other computer on {bind}… Keep Honeycomb open.") } else { "Connecting and checking the other computer's identity…".into() };
        std::thread::spawn(move || {
            let result = if accept { pairing::accept_pairing(&bind, &passphrase, &code) } else { pairing::pair_with_peer(&address, &passphrase, &code) }
                .map_err(|error| format!("{error:#}"));
            passphrase.zeroize();
            let _ = tx.send(result);
        });
    }

    fn refresh_backup_estimate(&mut self) {
        let source = PathBuf::from(self.backup_source.trim());
        let repo = PathBuf::from(self.backup_repo.trim());
        match backup::folder_stats(&source) {
            Ok(stats) => {
                let overhead = (stats.files as u64).saturating_mul(128).saturating_add(1024 * 1024);
                let required = stats.bytes.saturating_add(overhead);
                let repo_stats = if repo.is_dir() { backup::folder_stats(&repo).ok() } else { None };
                self.backup_folder_summary = match repo_stats {
                    Some(existing) => format!(
                        "Complete first copy: about {} for {} files. Current repository: {}.",
                        format_bytes(required), stats.files, format_bytes(existing.bytes)
                    ),
                    None => format!(
                        "Complete first copy: about {} for {} files. Choose a separate repository folder to store it.",
                        format_bytes(required), stats.files
                    ),
                };
            }
            Err(error) => self.backup_folder_summary = format!("Choose a valid source folder to calculate its size: {error:#}"),
        }
    }

    fn save_selected_peer_name(&mut self) {
        if self.selected_peer_id.is_empty() {
            self.pairing_status = "Choose a trusted device first.".into();
            return;
        }
        match pairing::set_peer_nickname(&self.selected_peer_id, &self.peer_nickname) {
            Ok(()) => {
                self.pairing_status = if self.peer_nickname.trim().is_empty() { "Friendly name cleared.".into() } else { format!("Saved as {} on this computer.", self.peer_nickname.trim()) };
                self.refresh_peers();
            }
            Err(error) => self.pairing_status = format!("Could not save device name: {error:#}"),
        }
    }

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
