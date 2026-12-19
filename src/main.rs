mod apps;
mod backup;
mod friends;
mod identity;
mod pairing;
mod peer;
mod scripture;
mod scripture_ai;
mod scripture_text;
mod vault;
mod workspace;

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
    profile: workspace::Profile,
    profile_loaded: bool,
    workspace_status: String,
    files: Vec<PathBuf>,
    media: Vec<PathBuf>,
    document_name: String,
    document_body: String,
    editor_path: Option<PathBuf>,
    rename_path: Option<PathBuf>,
    rename_name: String,
    app_search: String,
    apps_loaded: bool,
    installed_apps: Vec<apps::InstalledApp>,
    app_manifest_path: String,
    friend_name: String,
    friend_device_id: String,
    friend_stores_gb: String,
    we_store_gb: String,
    friend_scope: String,
    friend_agreements: Vec<friends::BackupAgreement>,
    friend_agreements_loaded: bool,
    scripture_search: String,
    scripture_section: String,
    scripture_hits: Vec<scripture_text::SearchHit>,
    scripture_text_status: String,
    ai_endpoint: String,
    ai_model: String,
    ai_api_key: String,
    ai_question: String,
    ai_status: String,
    ai_messages: Vec<scripture_ai::ChatMessage>,
    ai_history_loaded: bool,
    ai_busy: bool,
    ai_rx: Option<mpsc::Receiver<Result<String, String>>>,
}

impl eframe::App for HoneycombApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let ai_result = self.ai_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(result) = ai_result {
            self.ai_rx = None;
            self.ai_busy = false;
            match result {
                Ok(answer) => {
                    self.ai_messages.push(scripture_ai::ChatMessage { role: "assistant".into(), content: answer });
                    self.ai_status = "Answer received and saved in your Honeycomb Space.".into();
                    if let Err(e) = scripture_ai::save_history(&self.ai_messages) { self.ai_status = format!("Answer received, but saving the conversation failed: {e:#}"); }
                }
                Err(error) => self.ai_status = error,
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
        if !self.profile_loaded {
            match workspace::load_profile() {
                Ok(profile) => { self.profile = profile; self.profile_loaded = true; }
                Err(e) => { self.workspace_status = format!("Could not load profile: {e:#}"); self.profile_loaded = true; }
            }
        }
        if !self.apps_loaded {
            match apps::load_registry() {
                Ok(registry) => self.installed_apps = registry.applications,
                Err(e) => self.workspace_status = format!("Could not load installed applications: {e:#}"),
            }
            self.apps_loaded = true;
        }
        if !self.friend_agreements_loaded {
            match friends::list() {
                Ok(items) => self.friend_agreements = items,
                Err(e) => self.workspace_status = format!("Could not load friend agreements: {e:#}"),
            }
            self.friend_agreements_loaded = true;
        }
        // Protect the complete Honeycomb personal workspace by default: profile,
        // Files, and Media. The user can still choose another source folder.
        if self.backup_source.is_empty() {
            match workspace::root() {
                Ok(path) => self.backup_source = path.to_string_lossy().to_string(),
                Err(e) => self.backup_status = format!("Could not locate Honeycomb Space: {e:#}"),
            }
        }

        // Modern, calm visual system: warm canvas, deep-green navigation,
        // generous spacing, and restrained accent colors.
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(12.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 9.0);
        style.visuals = egui::Visuals::light();
        style.visuals.panel_fill = egui::Color32::from_rgb(247, 247, 242);
        style.visuals.window_fill = egui::Color32::from_rgb(255, 255, 251);
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(235, 239, 231);
        style.visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(44, 62, 49);
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(218, 231, 216);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(197, 218, 195);
        style.visuals.selection.bg_fill = egui::Color32::from_rgb(91, 133, 91);
        style.visuals.override_text_color = Some(egui::Color32::from_rgb(42, 53, 44));
        ctx.set_style(style);

        egui::TopBottomPanel::top("header").exact_height(66.0).show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(8.0);
                ui.heading(egui::RichText::new("honeycomb").size(27.0).strong().color(egui::Color32::from_rgb(42, 83, 57)));
                ui.label(egui::RichText::new("YOUR DIGITAL HOME").small().strong().color(egui::Color32::from_rgb(126, 139, 125)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Settings").clicked() { self.current_page = "Settings".into(); }
                    if self.current_page != "Home" && ui.button("← Home").clicked() {
                        self.current_page = "Home".into();
                    }
                    ui.label(egui::RichText::new("PRIVATE SPACE").small().strong().color(egui::Color32::from_rgb(90, 119, 92)));
                });
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::none().fill(egui::Color32::from_rgb(247, 247, 242)).inner_margin(egui::Margin::symmetric(20.0, 16.0))).show(ctx, |ui| {
            let current_page = self.current_page.clone();
            match current_page.as_str() {
                "Home" => {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("WELCOME TO HONEYCOMB").small().strong().color(egui::Color32::from_rgb(94, 128, 100)));
                    ui.add_space(3.0);
                    ui.heading(egui::RichText::new("Welcome to your world.").size(30.0).strong().color(egui::Color32::from_rgb(39, 59, 46)));
                    ui.label(egui::RichText::new("Your people. Your memories. Your digital home.").size(16.0).color(egui::Color32::from_rgb(105, 116, 105)));
                    ui.add_space(12.0);

                    // The Promise Project lives inside My Space, not as a standalone home tile.
                    let tiles = [
                        ("⌂", "My Space", "Everything that's yours.", egui::Color32::from_rgb(255, 205, 55), "My Space"),
                        ("♡", "My People", "Friends, family and community.", egui::Color32::from_rgb(255, 105, 125), "People"),
                        ("▤", "My Files", "Your digital belongings.", egui::Color32::from_rgb(75, 190, 235), "Files"),
                        ("✧", "My Protection", "Keep what matters safe.", egui::Color32::from_rgb(160, 220, 90), "Backup"),
                        ("♫", "My Media", "Music, movies and memories.", egui::Color32::from_rgb(190, 135, 235), "Media"),
                        ("✿", "My World", "Discover tools and possibilities.", egui::Color32::from_rgb(255, 155, 55), "Applications"),
                    ];
                    let gap = 12.0;
                    let width = ui.available_width().max(220.0);
                    let columns = if width >= 960.0 { 3 } else if width >= 590.0 { 2 } else { 1 };
                    let tile_width = ((width - gap * (columns - 1) as f32) / columns as f32).max(180.0);
                    let rows = (tiles.len() + columns - 1) / columns;
                    let tile_height = ((ui.available_height() - 150.0).max(210.0) / rows as f32).clamp(92.0, 132.0);
                    egui::Grid::new("honeycomb_home_tiles")
                        .num_columns(columns)
                        .spacing([gap, gap])
                        .show(ui, |ui| {
                            for (index, (symbol, title, description, fill, destination)) in tiles.iter().enumerate() {
                                let label = egui::RichText::new(format!("{symbol}\n{title}\n{description}"))
                                    .size(15.0).strong().color(egui::Color32::from_rgb(43, 54, 44));
                                let response = ui.add_sized(
                                    [tile_width, tile_height],
                                    egui::Button::new(label)
                                        .fill(*fill)
                                        .stroke(egui::Stroke::new(2.5, egui::Color32::from_rgb(35, 35, 35)))
                                        .rounding(egui::Rounding::same(8.0))
                                );
                                if response.clicked() { self.current_page = (*destination).into(); }
                                if (index + 1) % columns == 0 { ui.end_row(); }
                            }
                        });
                    let home_apps: Vec<_> = self.installed_apps.iter()
                        .filter(|app| app.manifest.id != "org.honeycomb.promise-project").cloned().collect();
                    if !home_apps.is_empty() {
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("YOUR INSTALLED APPLICATIONS").small().strong().color(egui::Color32::from_rgb(94, 128, 100)));
                        ui.horizontal_wrapped(|ui| {
                            for app in home_apps {
                                if ui.button(format!("{}  →", app.manifest.name)).clicked() {
                                    if app.manifest.id == "org.honeycomb.promise-project" {
                                        self.current_page = "Scripture".into();
                                    } else if let Err(e) = apps::open_app(&app) {
                                        self.workspace_status = format!("{}: {e:#}", app.manifest.name);
                                    }
                                }
                            }
                        });
                    }
                    ui.add_space(18.0);
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(238, 242, 234))
                        .rounding(egui::Rounding::same(14.0))
                        .inner_margin(egui::Margin::symmetric(18.0, 13.0))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new("⌘").size(25.0).color(egui::Color32::from_rgb(79, 112, 83)));
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new("A space that belongs to you").strong().size(16.0));
                                    ui.label("Build your own corner of Honeycomb, then invite the people you trust.");
                                });
                            });
                        });
                    ui.add_space(10.0);
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(255, 255, 251))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(226, 231, 222)))
                        .rounding(egui::Rounding::same(12.0))
                        .inner_margin(egui::Margin::same(15.0))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("WHAT IS WORKING").small().strong().color(egui::Color32::from_rgb(82, 119, 87)));
                            ui.label("Create and manage local files, import media, edit your profile, and make encrypted local backup snapshots.");
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new("Still in development: shared spaces, friend-to-friend backup automation, social features, and built-in media playback.").small().color(egui::Color32::from_rgb(112, 112, 102)));
                        });
                }
                "My Space" => {
                    ui.add_space(12.0);
                    ui.heading(egui::RichText::new("My Space").size(29.0));
                    ui.label("The things that make your Honeycomb yours.");
                    ui.add_space(18.0);
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(255, 215, 70))
                        .stroke(egui::Stroke::new(3.0, egui::Color32::from_rgb(35, 35, 35)))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(18.0))
                        .show(ui, |ui| {
                            ui.heading(egui::RichText::new("✦  THE PROMISE PROJECT").size(19.0).strong());
                            ui.label("Your Scripture and faith workspace — all its tools live together here.");
                            ui.label("Bible AI conversation  •  God's promises  •  angel encounters  •  Scripture library  •  research");
                            if ui.button("Open The Promise Project  →").clicked() {
                                self.scripture_section = "Chat".into();
                                self.current_page = "Scripture".into();
                            }
                        });
                    ui.add_space(14.0);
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
                    ui.label("Protect your Honeycomb Space: profile, Files, and Media are selected by default. Snapshots are encrypted locally; automatic peer replication is not implemented yet.");
                    ui.add_space(8.0);
                    ui.group(|ui| {
                        ui.heading("Protect a folder");
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Folder to protect");
                            ui.text_edit_singleline(&mut self.backup_source);
                            if ui.button("Browse…").clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() { self.backup_source = path.to_string_lossy().to_string(); }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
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
                        ui.horizontal_wrapped(|ui| {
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
                        ui.horizontal_wrapped(|ui| {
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
                    ui.horizontal_wrapped(|ui| {
                        ui.label("One-time pairing code");
                        ui.text_edit_singleline(&mut self.pairing_code);
                        if ui.button("Generate").clicked() { self.pairing_code = pairing::generate_pairing_code(); self.pairing_status = "Share this code with the other device.".into(); }
                    });
                    ui.horizontal_wrapped(|ui| { ui.label("Peer address"); ui.text_edit_singleline(&mut self.peer_address); });
                    ui.horizontal_wrapped(|ui| { ui.label("Listen address"); ui.text_edit_singleline(&mut self.pair_bind_address); });
                    ui.horizontal_wrapped(|ui| {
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
                    ui.horizontal_wrapped(|ui| {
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
                    ui.horizontal_wrapped(|ui| {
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
                    ui.heading("My Media");
                    ui.label("Import your personal photos, music, and videos into Honeycomb.");
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Import media…").clicked() {
                            if let Some(source) = rfd::FileDialog::new().pick_file() {
                                match workspace::media_dir().and_then(|dir| workspace::import_file(&source, &dir)) {
                                    Ok(path) => self.workspace_status = format!("Added {} to My Media.", path.file_name().unwrap_or_default().to_string_lossy()),
                                    Err(e) => self.workspace_status = format!("Media import failed: {e:#}"),
                                }
                            }
                        }
                        if ui.button("Refresh library").clicked() {
                            self.media = workspace::media_dir().and_then(|dir| workspace::list_files(&dir)).unwrap_or_default();
                        }
                    });
                    if self.media.is_empty() {
                        self.media = workspace::media_dir().and_then(|dir| workspace::list_files(&dir)).unwrap_or_default();
                    }
                    ui.separator();
                    ui.heading(format!("Your media ({})", self.media.len()));
                    for path in self.media.clone() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(path.file_name().unwrap_or_default().to_string_lossy());
                            if ui.button("Play / Open").clicked() {
                                if let Err(e) = workspace::open_file(&path) { self.workspace_status = format!("Could not open media: {e:#}"); }
                            }
                            if ui.button("Remove").clicked() {
                                match workspace::media_dir().and_then(|dir| workspace::delete_file(&path, &dir)) {
                                    Ok(()) => self.media.retain(|p| p != &path),
                                    Err(e) => self.workspace_status = format!("Remove failed: {e:#}"),
                                }
                            }
                        });
                    }
                    if !self.workspace_status.is_empty() { ui.label(&self.workspace_status); }
                    ui.weak("Playback opens supported media in your computer's default player. Built-in playback, photo organization, and device-to-device media sync are not included yet.");
                }
                "People" | "Connections" => {
                    ui.heading("My People");
                    ui.label("Your profile and trusted backup partnerships.");
                    ui.add_space(8.0);
                    ui.label("Display name");
                    ui.text_edit_singleline(&mut self.profile.display_name);
                    ui.label("About me");
                    ui.add(egui::TextEdit::multiline(&mut self.profile.about).desired_rows(3).desired_width(f32::INFINITY));
                    ui.label("Location (optional)");
                    ui.text_edit_singleline(&mut self.profile.location);
                    if ui.button("Save profile").clicked() {
                        match workspace::save_profile(&self.profile) {
                            Ok(()) => self.workspace_status = "Profile saved on this device.".into(),
                            Err(e) => self.workspace_status = format!("Could not save profile: {e:#}"),
                        }
                    }
                    ui.separator();
                    ui.heading("Friend backup portal");
                    ui.label("Create a specific storage agreement with a friend. The two directions are negotiated independently; equal amounts are never assumed.");
                    ui.label("Friend's name");
                    ui.text_edit_singleline(&mut self.friend_name);
                    ui.label("Friend's Honeycomb device ID");
                    ui.text_edit_singleline(&mut self.friend_device_id);
                    ui.label("Storage they reserve for your backups (GB)");
                    ui.text_edit_singleline(&mut self.friend_stores_gb);
                    ui.label("Storage you reserve for their backups (GB)");
                    ui.text_edit_singleline(&mut self.we_store_gb);
                    ui.label("Folders or data covered (comma separated)");
                    ui.text_edit_singleline(&mut self.friend_scope);
                    if ui.button("Create agreement proposal").clicked() {
                        let their_space = self.friend_stores_gb.trim().parse::<u64>();
                        let our_space = self.we_store_gb.trim().parse::<u64>();
                        let scope: Vec<String> = self.friend_scope.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
                        match (their_space, our_space) {
                            (Ok(their), Ok(ours)) => match friends::add(&self.friend_name, &self.friend_device_id, their, ours, scope) {
                                Ok(_) => {
                                    self.workspace_status = "Agreement proposal saved on this device. It is not active until your friend reviews and confirms the same terms.".into();
                                    self.friend_name.clear(); self.friend_device_id.clear(); self.friend_stores_gb.clear(); self.we_store_gb.clear(); self.friend_scope.clear();
                                    self.friend_agreements = friends::list().unwrap_or_default();
                                }
                                Err(e) => self.workspace_status = format!("Could not create proposal: {e:#}"),
                            },
                            _ => self.workspace_status = "Enter whole-number GB amounts in both storage fields.".into(),
                        }
                    }
                    if !self.workspace_status.is_empty() { ui.label(&self.workspace_status); }
                    ui.separator();
                    ui.heading("Exchange signed proposals");
                    ui.label("Both computers must already be paired in My Network. Export a signed proposal, send the file to your friend, and have them import it here.");
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Export latest signed proposal…").clicked() {
                            if self.backup_passphrase.len() < 12 {
                                self.workspace_status = "Enter this device's identity passphrase in the backup passphrase field before exporting.".into();
                            } else if let Some(agreement) = self.friend_agreements.last() {
                                if let Some(path) = rfd::FileDialog::new().set_file_name("honeycomb-proposal.json").save_file() {
                                    match friends::export_proposal(&agreement.id, &self.backup_passphrase, &path) {
                                        Ok(()) => self.workspace_status = format!("Signed proposal exported to {}. Send this file to the paired friend.", path.display()),
                                        Err(e) => self.workspace_status = format!("Could not export signed proposal: {e:#}"),
                                    }
                                }
                                self.backup_passphrase.zeroize();
                            } else {
                                self.workspace_status = "Create a proposal first.".into();
                            }
                        }
                        if ui.button("Import friend's signed proposal…").clicked() {
                            if let Some(path) = rfd::FileDialog::new().add_filter("Honeycomb proposal", &["json"]).pick_file() {
                                match friends::import_proposal(&path) {
                                    Ok(agreement) => {
                                        self.workspace_status = format!("Authenticated proposal from {} imported. Review its terms; it is not yet accepted or active.", agreement.friend_name);
                                        self.friend_agreements = friends::list().unwrap_or_default();
                                    }
                                    Err(e) => self.workspace_status = format!("Proposal import rejected: {e:#}"),
                                }
                            }
                        }
                    });
                    if !self.workspace_status.is_empty() { ui.label(&self.workspace_status); }
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.heading("Your backup agreements");
                        if ui.button("Refresh").clicked() {
                            match friends::list() {
                                Ok(items) => { self.friend_agreements = items; self.workspace_status = "Friend agreements refreshed from this device.".into(); }
                                Err(e) => self.workspace_status = format!("Could not refresh friend agreements: {e:#}"),
                            }
                        }
                    });
                    if self.friend_agreements.is_empty() {
                        ui.weak("No friend agreements yet. Add a friend above to propose specific storage terms.");
                    } else {
                        for agreement in &self.friend_agreements {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.heading(&agreement.friend_name);
                                ui.label(format!("Device: {}", agreement.friend_device_id));
                                ui.label(format!("They reserve for you: {} GB", agreement.friend_stores_gb));
                                ui.label(format!("You reserve for them: {} GB", agreement.we_store_gb));
                                ui.label(format!("Protected data: {}", agreement.data_scope.join(", ")));
                                ui.label(egui::RichText::new(&agreement.status).strong().color(egui::Color32::from_rgb(153, 105, 45)));
                            });
                            ui.add_space(6.0);
                        }
                    }
                    ui.weak("Signed proposal exchange is a manual file handoff and requires prior device pairing. Import authenticates the sender and rejects altered or misdirected terms. Mutual acceptance, actual disk reservation, scheduled encrypted replication, retry, and restore from a peer are not implemented yet; importing a proposal does not start backup.");
                }
                "Files" => {
                    ui.heading("My Files");
                    ui.label("Create and manage files in your private Honeycomb space.");
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Import file…").clicked() {
                            if let Some(source) = rfd::FileDialog::new().pick_file() {
                                match workspace::files_dir().and_then(|dir| workspace::import_file(&source, &dir)) {
                                    Ok(path) => { self.workspace_status = format!("Imported {}.", path.file_name().unwrap_or_default().to_string_lossy()); }
                                    Err(e) => self.workspace_status = format!("Import failed: {e:#}"),
                                }
                            }
                        }
                        if ui.button("New text document").clicked() {
                            self.editor_path = None;
                            self.document_name = "New document".into();
                            self.document_body.clear();
                        }
                        if ui.button("Refresh").clicked() {
                            self.files = workspace::files_dir().and_then(|dir| workspace::list_files(&dir)).unwrap_or_default();
                        }
                    });
                    if !self.document_name.is_empty() || self.editor_path.is_some() {
                        ui.separator();
                        ui.heading(if self.editor_path.is_some() { "Edit document" } else { "New document" });
                        ui.label("Document name");
                        ui.text_edit_singleline(&mut self.document_name);
                        ui.add(egui::TextEdit::multiline(&mut self.document_body).desired_rows(12).desired_width(f32::INFINITY));
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Save document").clicked() {
                                let result = if let Some(path) = &self.editor_path {
                                    workspace::save_document(path, &self.document_body).map(|_| path.clone())
                                } else {
                                    workspace::create_document(&self.document_name, &self.document_body)
                                };
                                match result {
                                    Ok(path) => {
                                        self.workspace_status = format!("Saved {}.", path.file_name().unwrap_or_default().to_string_lossy());
                                        self.editor_path = Some(path);
                                        self.files = workspace::files_dir().and_then(|dir| workspace::list_files(&dir)).unwrap_or_default();
                                    }
                                    Err(e) => self.workspace_status = format!("Could not save document: {e:#}"),
                                }
                            }
                            if ui.button("Close editor").clicked() {
                                self.editor_path = None;
                                self.document_name.clear();
                                self.document_body.clear();
                            }
                        });
                    }
                    ui.separator();
                    if self.files.is_empty() {
                        self.files = workspace::files_dir().and_then(|dir| workspace::list_files(&dir)).unwrap_or_default();
                    }
                    ui.heading(format!("Your files ({})", self.files.len()));
                    for path in self.files.clone() {
                        ui.horizontal_wrapped(|ui| {
                            let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                            if self.rename_path.as_ref() == Some(&path) {
                                ui.add(egui::TextEdit::singleline(&mut self.rename_name).desired_width(190.0));
                                if ui.button("Save name").clicked() {
                                    match workspace::files_dir().and_then(|dir| workspace::rename_file(&path, &dir, &self.rename_name)) {
                                        Ok(new_path) => {
                                            self.workspace_status = format!("Renamed to {}.", new_path.file_name().unwrap_or_default().to_string_lossy());
                                            self.files = workspace::files_dir().and_then(|dir| workspace::list_files(&dir)).unwrap_or_default();
                                            self.rename_path = None;
                                            self.rename_name.clear();
                                        }
                                        Err(e) => self.workspace_status = format!("Rename failed: {e:#}"),
                                    }
                                }
                                if ui.button("Cancel").clicked() { self.rename_path = None; self.rename_name.clear(); }
                            } else {
                                ui.label(&name);
                                if path.extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("txt")).unwrap_or(false) && ui.button("Edit").clicked() {
                                    match workspace::read_document(&path) {
                                        Ok(body) => { self.document_name = path.file_stem().unwrap_or_default().to_string_lossy().to_string(); self.document_body = body; self.editor_path = Some(path.clone()); }
                                        Err(e) => self.workspace_status = format!("Could not open document: {e:#}"),
                                    }
                                } else if ui.button("Open").clicked() {
                                    if let Err(e) = workspace::open_file(&path) { self.workspace_status = format!("Could not open file: {e:#}"); }
                                }
                                if ui.button("Rename").clicked() {
                                    self.rename_name = name;
                                    self.rename_path = Some(path.clone());
                                }
                                if ui.button("Delete").clicked() {
                                    match workspace::files_dir().and_then(|dir| workspace::delete_file(&path, &dir)) {
                                        Ok(()) => self.files.retain(|p| p != &path),
                                        Err(e) => self.workspace_status = format!("Delete failed: {e:#}"),
                                    }
                                }
                            }
                        });
                    }
                    if !self.workspace_status.is_empty() { ui.label(&self.workspace_status); }
                    ui.weak("Files are stored locally in your Honeycomb Space. They are included when you back up the default Honeycomb Space folder; peer replication is not yet automatic.");
                }
                "Scripture" => {
                    if self.scripture_section.is_empty() { self.scripture_section = "Chat".into(); }
                    if !self.ai_history_loaded {
                        match scripture_ai::load_history() {
                            Ok(messages) => self.ai_messages = messages,
                            Err(e) => self.ai_status = format!("Could not load saved Bible AI conversation: {e:#}"),
                        }
                        match scripture_ai::load_settings() {
                            Ok(settings) => {
                                self.ai_endpoint = settings.endpoint;
                                self.ai_model = settings.model;
                            }
                            Err(e) => self.ai_status = format!("Could not load Bible AI model settings: {e:#}"),
                        }
                        self.ai_history_loaded = true;
                    }
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("THE PROMISE PROJECT • SCRIPTURE-GUIDED AI").small().strong().color(egui::Color32::from_rgb(91, 133, 91)));
                    ui.heading(egui::RichText::new("Bible AI").size(29.0).strong());
                    ui.label("Ask questions, explore God's promises, study angel-human encounters, and examine Scripture with source-aware AI.");
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut self.scripture_section, "Chat".to_string(), "AI conversation");
                        ui.selectable_value(&mut self.scripture_section, "Promises".to_string(), "God's promises");
                        ui.selectable_value(&mut self.scripture_section, "Angels".to_string(), "Angel encounters");
                        ui.selectable_value(&mut self.scripture_section, "Principles".to_string(), "AI principles");
                        ui.selectable_value(&mut self.scripture_section, "Text Library".to_string(), "Complete texts");
                        ui.selectable_value(&mut self.scripture_section, "Research".to_string(), "Scripture research");
                    });
                    ui.add_space(6.0);
                    ui.add(egui::TextEdit::singleline(&mut self.scripture_search)
                        .hint_text("Search topics, people, references or words…")
                        .desired_width(ui.available_width().min(520.0)));
                    if self.scripture_section == "Chat" {
                        ui.heading("Talk through Scripture");
                        ui.label("The Promise Project combines Scripture retrieval with an AI model. The AI follows the project's truthfulness, context, humility, and non-coercion principles.");
                        ui.group(|ui| {
                            ui.label("AI endpoint (OpenAI-compatible)");
                            ui.add(egui::TextEdit::singleline(&mut self.ai_endpoint).desired_width(f32::INFINITY));
                            ui.label("Model name");
                            ui.text_edit_singleline(&mut self.ai_model);
                            ui.label("API key (optional for local Ollama; kept in memory only and never saved with your conversation)");
                            ui.add(egui::TextEdit::singleline(&mut self.ai_api_key).password(true).desired_width(f32::INFINITY));
                            ui.weak("Local default: Ollama at http://127.0.0.1:11434/v1/chat/completions with model qwen2.5:7b. You must have Ollama and that model installed. For a hosted provider, enter its OpenAI-compatible endpoint, model, and API key.");
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.ai_question)
                                .hint_text("Ask a question about Scripture, promises, suffering, forgiveness…")
                                .desired_width((ui.available_width() - 110.0).max(160.0)));
                            if ui.add_enabled(!self.ai_busy, egui::Button::new(if self.ai_busy { "Thinking…" } else { "Ask Bible AI" })).clicked() {
                                let question = self.ai_question.trim().to_string();
                                if question.is_empty() {
                                    self.ai_status = "Enter a question first.".into();
                                } else {
                                    self.ai_messages.push(scripture_ai::ChatMessage { role: "user".into(), content: question.clone() });
                                    if let Err(e) = scripture_ai::save_history(&self.ai_messages) {
                                        self.ai_status = format!("Could not save your question: {e:#}");
                                    } else {
                                        let endpoint = self.ai_endpoint.clone();
                                        let model = self.ai_model.clone();
                                        let key = self.ai_api_key.clone();
                                        if let Err(e) = scripture_ai::save_settings(&scripture_ai::AiSettings {
                                            endpoint: endpoint.clone(),
                                            model: model.clone(),
                                        }) {
                                            self.ai_status = format!("Could not save model settings: {e:#}");
                                        }
                                        let history = self.ai_messages.clone();
                                        let context = scripture_ai::retrieve_context(&question);
                                        let (tx, rx) = mpsc::channel();
                                        self.ai_rx = Some(rx);
                                        self.ai_busy = true;
                                        self.ai_status = "Connecting to the AI model and retrieving local Scripture context…".into();
                                        std::thread::spawn(move || {
                                            let result = scripture_ai::answer(&endpoint, &model, &key, &history, &context)
                                                .map_err(|e| format!("{e:#}"));
                                            let _ = tx.send(result);
                                        });
                                        self.ai_question.clear();
                                    }
                                }
                            }
                            if ui.button("Clear conversation").clicked() && !self.ai_busy {
                                self.ai_messages.clear();
                                self.ai_status = match scripture_ai::save_history(&self.ai_messages) {
                                    Ok(()) => "Conversation cleared from this device.".into(),
                                    Err(e) => format!("Could not clear saved conversation: {e:#}"),
                                };
                            }
                        });
                        if !self.ai_status.is_empty() { ui.label(&self.ai_status); }
                        egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, false]).show(ui, |ui| {
                            for message in self.ai_messages.iter().rev().take(30).collect::<Vec<_>>().into_iter().rev() {
                                let is_user = message.role == "user";
                                egui::Frame::group(ui.style())
                                    .fill(if is_user { egui::Color32::from_rgb(238, 242, 234) } else { egui::Color32::from_rgb(255, 255, 251) })
                                    .rounding(egui::Rounding::same(10.0))
                                    .inner_margin(egui::Margin::same(11.0))
                                    .show(ui, |ui| {
                                        ui.label(egui::RichText::new(if is_user { "YOU" } else { "BIBLE AI" }).small().strong().color(egui::Color32::from_rgb(78, 119, 83)));
                                        ui.label(&message.content);
                                    });
                                ui.add_space(6.0);
                            }
                        });
                        ui.weak("Your conversation is saved locally in Honeycomb Space under Bible AI and is included in your normal Space backup. The API key is not saved. The AI model runs locally only if you configure a local model server; hosted model providers may process prompts on their own systems.");
                    }
                    if self.scripture_section == "Text Library" {
                        ui.label("Bring complete source texts into your private Honeycomb library. Imported texts stay on this device and are included in your normal Honeycomb Space backup.");
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Import Bible text / chapter ZIP…").clicked() {
                                if let Some(paths) = rfd::FileDialog::new()
                                    .add_filter("Bible text or ZIP", &["zip", "txt", "usfm", "xml", "md"])
                                    .pick_files() {
                                    let mut added = 0usize;
                                    let mut errors = Vec::new();
                                    for path in paths {
                                        match scripture_text::import_file(&path) {
                                            Ok(count) => added += count,
                                            Err(e) => errors.push(format!("{}: {e:#}", path.file_name().unwrap_or_default().to_string_lossy())),
                                        }
                                    }
                                    self.scripture_text_status = if errors.is_empty() {
                                        format!("Imported {added} text file(s) into the local Scripture Library.")
                                    } else {
                                        format!("Imported {added} file(s). {}", errors.join(" | "))
                                    };
                                }
                            }
                            if ui.button("Download and install complete KJV").clicked() {
                                self.scripture_text_status = match scripture_text::download_kjv() {
                                    Ok(count) => format!("Installed the KJV: {count} chapter text file(s). It is now available for offline search."),
                                    Err(e) => format!("KJV download/install failed: {e:#}"),
                                };
                            }
                            if ui.button("Download and install 1 Enoch (R. H. Charles, 1917)").clicked() {
                                self.scripture_text_status = match scripture_text::download_enoch() {
                                    Ok(_) => "Installed 1 Enoch (R. H. Charles, 1917). It is now available for offline search.".into(),
                                    Err(e) => format!("1 Enoch download/install failed: {e:#}"),
                                };
                            }
                        });
                        if !self.scripture_text_status.is_empty() { ui.label(&self.scripture_text_status); }
                        ui.weak("The KJV is the primary 66-book Bible text. 1 Enoch is offered separately as an additional ancient Jewish text in R. H. Charles's 1917 English translation; it is not silently added to the KJV canon. Both are stored locally and searchable offline after installation.");
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Search imported texts").clicked() {
                                self.scripture_hits = scripture_text::search(&self.scripture_search, 100).unwrap_or_else(|e| {
                                    self.scripture_text_status = format!("Search failed: {e:#}");
                                    Vec::new()
                                });
                            }
                            if ui.button("Clear results").clicked() { self.scripture_hits.clear(); }
                        });
                        ui.label(format!("{} search result(s) shown", self.scripture_hits.len()));
                        for hit in &self.scripture_hits {
                            egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(8.0)).show(ui, |ui| {
                                ui.label(egui::RichText::new(format!("{} • line {}", hit.file_name, hit.line_number)).small().strong().color(egui::Color32::from_rgb(78, 119, 83)));
                                ui.label(&hit.excerpt);
                            });
                        }
                        ui.weak("Search is local and text-based. Results preserve the source filename and line number; they are discovery aids, not a substitute for checking the surrounding chapter and edition.");
                    }
                    let query = self.scripture_search.trim().to_lowercase();
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        match self.scripture_section.as_str() {
                            "Chat" => {}
                            "Angels" => {
                                ui.label(egui::RichText::new("Recorded encounters between angels and people").strong());
                                ui.weak("These are selected starting points, not yet an exhaustive catalogue of every angelic appearance.");
                                for item in scripture::ANGEL_ENCOUNTERS.iter().filter(|item| {
                                    query.is_empty() || format!("{} {} {} {} {}", item.person, item.reference, item.summary, item.observation, item.tags).to_lowercase().contains(&query)
                                }) {
                                    egui::Frame::group(ui.style()).rounding(egui::Rounding::same(10.0)).inner_margin(egui::Margin::same(12.0)).show(ui, |ui| {
                                        ui.heading(item.person);
                                        ui.label(egui::RichText::new(item.reference).small().strong().color(egui::Color32::from_rgb(78, 119, 83)));
                                        ui.label(item.summary);
                                        ui.label(egui::RichText::new(format!("Research observation: {}", item.observation)).small());
                                    });
                                    ui.add_space(6.0);
                                }
                            }
                            "Research" => {
                                ui.heading("Scripture Research");
                                ui.label("Ask a study question or enter a topic. Honeycomb searches your locally installed KJV and 1 Enoch texts and returns source-labelled passages.");
                                ui.add(egui::TextEdit::multiline(&mut self.scripture_search)
                                    .hint_text("For example: What does Scripture say about angels and judgment?")
                                    .desired_width(ui.available_width())
                                    .desired_rows(3));
                                if ui.button("Find relevant passages").clicked() {
                                    self.scripture_hits = scripture_text::search(&self.scripture_search, 30).unwrap_or_else(|e| {
                                        self.scripture_text_status = format!("Research search failed: {e:#}");
                                        Vec::new()
                                    });
                                }
                                ui.label(format!("{} passage match(es)", self.scripture_hits.len()));
                                for hit in &self.scripture_hits {
                                    egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(9.0)).show(ui, |ui| {
                                        ui.label(egui::RichText::new(format!("{} • line {}", hit.file_name, hit.line_number)).small().strong().color(egui::Color32::from_rgb(78, 119, 83)));
                                        ui.label(&hit.excerpt);
                                    });
                                }
                                ui.weak("Research prototype: this version retrieves matching text locally; it does not yet generate AI explanations. The conversational AI engine will be added as a separate, clearly identified layer so it can cite these sources rather than invent passages.");
                            }
                            "Principles" => {
                                ui.label(egui::RichText::new("Proposed principles for a Scripture-guided AI").strong());
                                ui.weak("These are modern ethical applications drawn by analogy from biblical passages—not claims that AI is an angel or has angelic authority.");
                                for item in scripture::AI_PRINCIPLES.iter().filter(|item| {
                                    query.is_empty() || format!("{} {} {} {}", item.title, item.description, item.reference, item.reasoning).to_lowercase().contains(&query)
                                }) {
                                    egui::Frame::group(ui.style()).rounding(egui::Rounding::same(10.0)).inner_margin(egui::Margin::same(12.0)).show(ui, |ui| {
                                        ui.heading(item.title);
                                        ui.label(item.description);
                                        ui.label(egui::RichText::new(format!("Biblical basis: {}", item.reference)).small().strong().color(egui::Color32::from_rgb(78, 119, 83)));
                                        ui.label(egui::RichText::new(item.reasoning).small());
                                    });
                                    ui.add_space(6.0);
                                }
                            }
                            _ => {
                                ui.label(egui::RichText::new("Selected promises of God").strong());
                                ui.weak("Starter collection only. This is not the complete 7,487-item catalogue, and the historical count and classifications still require independent verification.");
                                for item in scripture::PROMISES.iter().filter(|item| {
                                    query.is_empty() || format!("{} {} {} {} {} {}", item.reference, item.recipient, item.topic, item.summary, item.text, item.context).to_lowercase().contains(&query)
                                }) {
                                    egui::Frame::group(ui.style()).rounding(egui::Rounding::same(10.0)).inner_margin(egui::Margin::same(12.0)).show(ui, |ui| {
                                        ui.heading(item.topic);
                                        ui.label(egui::RichText::new(item.reference).small().strong().color(egui::Color32::from_rgb(78, 119, 83)));
                                        ui.label(egui::RichText::new(format!("“{}”", item.text)).italics());
                                        ui.label(format!("Recipient / audience: {}", item.recipient));
                                        ui.label(egui::RichText::new(format!("Context: {}", item.context)).small());
                                        ui.label(egui::RichText::new(item.summary).small());
                                    });
                                    ui.add_space(6.0);
                                }
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.weak("Research standard: distinguish the passage itself, its original audience and context, and any present-day application. The library does not generate divine messages or replace personal study of Scripture.");
                }
                "Applications" => {
                    if !self.apps_loaded {
                        match apps::load_registry() {
                            Ok(registry) => self.installed_apps = registry.applications,
                            Err(e) => self.workspace_status = format!("Could not load installed applications: {e:#}"),
                        }
                        self.apps_loaded = true;
                    }
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("APPLICATION MANAGER").small().strong().color(egui::Color32::from_rgb(91, 133, 91)));
                    ui.heading(egui::RichText::new("Installed applications").size(25.0));
                    ui.label("Install a Honeycomb app manifest to register a tile and create an isolated app-data folder. Uninstalling a tile preserves its data.");
                    ui.horizontal_wrapped(|ui| {
                        ui.text_edit_singleline(&mut self.app_manifest_path);
                        if ui.button("Browse manifest…").clicked() {
                            if let Some(path) = rfd::FileDialog::new().add_filter("Honeycomb app manifest", &["json"]).pick_file() {
                                self.app_manifest_path = path.to_string_lossy().to_string();
                            }
                        }
                        if ui.button("Install manifest").clicked() {
                            if self.app_manifest_path.trim().is_empty() {
                                self.workspace_status = "Choose a Honeycomb app manifest JSON file first.".into();
                            } else {
                                match apps::load_registry().and_then(|mut registry| {
                                    let message = apps::install_manifest(std::path::Path::new(self.app_manifest_path.trim()), &mut registry)?;
                                    self.installed_apps = registry.applications;
                                    Ok(message)
                                }) {
                                    Ok(message) => self.workspace_status = message,
                                    Err(e) => self.workspace_status = format!("Could not install app: {e:#}"),
                                }
                            }
                        }
                    });
                    for app in self.installed_apps.clone().into_iter()
                        .filter(|app| app.manifest.id != "org.honeycomb.promise-project") {
                        egui::Frame::group(ui.style()).rounding(egui::Rounding::same(10.0)).inner_margin(egui::Margin::same(12.0)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.heading(&app.manifest.name);
                                    ui.label(egui::RichText::new(format!("{} • v{}", app.manifest.runtime.label(), app.manifest.version)).small());
                                    ui.label(&app.manifest.description);
                                    ui.weak(format!("Private data: {}", app.data_directory));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if app.manifest.id != "org.honeycomb.promise-project" && ui.button("Uninstall tile").clicked() {
                                        match apps::load_registry().and_then(|mut registry| {
                                            apps::uninstall(&app.manifest.id, &mut registry)?;
                                            self.installed_apps = registry.applications;
                                            Ok(())
                                        }) {
                                            Ok(()) => self.workspace_status = format!("{} removed. Its app data was retained.", app.manifest.name),
                                            Err(e) => self.workspace_status = format!("Could not uninstall tile: {e:#}"),
                                        }
                                    }
                                    if ui.button(if app.manifest.id == "org.honeycomb.promise-project" { "Open Bible AI" } else { "Launch" }).clicked() {
                                        if app.manifest.id == "org.honeycomb.promise-project" {
                                            self.current_page = "Scripture".into();
                                        } else if let Err(e) = apps::open_app(&app) {
                                            self.workspace_status = format!("{}: {e:#}", app.manifest.name);
                                        }
                                    }
                                });
                            });
                        });
                    }
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("RUNTIME AVAILABILITY").small().strong().color(egui::Color32::from_rgb(104, 124, 105)));
                    ui.label("Available now: built-in Honeycomb modules and web-app tiles (opened in your default browser).");
                    ui.label("Planned runtime adapters: Windows compatibility (Wine), Linux containers, and Android runtime/emulation. These adapters are not installed or functional yet.");
                    ui.separator();
                    ui.label(egui::RichText::new("HONEYCOMB MARKETPLACE").small().strong().color(egui::Color32::from_rgb(91, 133, 91)));
                    ui.heading(egui::RichText::new("My World").size(29.0).strong());
                    ui.label("A home for useful freeware, creative tools, and optional integrations.");
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Find an app");
                        ui.add(egui::TextEdit::singleline(&mut self.app_search)
                            .hint_text("Search apps and tools…")
                            .desired_width(ui.available_width().min(300.0).max(130.0)));
                    });
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("START WITH THESE FREE TOOLS").small().strong().color(egui::Color32::from_rgb(104, 124, 105)));
                    let apps = [
                        ("LibreOffice", "Documents, spreadsheets and presentations", "Office", "TheDocumentFoundation.LibreOffice", "https://www.libreoffice.org/download/download-libreoffice/"),
                        ("VLC", "Play almost any local audio or video format", "Media", "VideoLAN.VLC", "https://www.videolan.org/vlc/"),
                        ("GIMP", "Powerful photo and image editing", "Creative", "GIMP.GIMP", "https://www.gimp.org/downloads/"),
                        ("Krita", "Digital painting and illustration", "Creative", "KDE.Krita", "https://krita.org/en/download/"),
                        ("Audacity", "Record and edit audio", "Media", "Audacity.Audacity", "https://www.audacityteam.org/download/"),
                        ("7-Zip", "Open and create compressed archives", "Utilities", "7zip.7zip", "https://www.7-zip.org/"),
                        ("Blender", "3D creation, animation and rendering", "Creative", "BlenderFoundation.Blender", "https://www.blender.org/download/"),
                        ("OBS Studio", "Record your screen and create video", "Media", "OBSProject.OBSStudio", "https://obsproject.com/download"),
                    ];
                    let query = self.app_search.to_lowercase();
                    let filtered: Vec<_> = apps.iter().filter(|(name, description, category, _, _)| {
                        query.is_empty() || format!("{name} {description} {category}").to_lowercase().contains(&query)
                    }).collect();
                    let gap = 10.0;
                    let width = ui.available_width().max(1.0);
                    let columns = if width >= 980.0 { 3 } else if width >= 610.0 { 2 } else { 1 };
                    let card_width = ((width - gap * (columns - 1) as f32) / columns as f32).max(1.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
                        for (name, description, category, package_id, url) in filtered.iter() {
                            ui.allocate_ui_with_layout(
                                egui::vec2(card_width, 178.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |card_ui| {
                                    egui::Frame::group(card_ui.style())
                                        .fill(egui::Color32::from_rgb(255, 255, 251))
                                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(226, 231, 222)))
                                        .rounding(egui::Rounding::same(12.0))
                                        .inner_margin(egui::Margin::same(10.0))
                                        .show(card_ui, |ui| {
                                            ui.set_width(card_width - 20.0);
                                            ui.label(egui::RichText::new("✦").size(18.0).color(egui::Color32::from_rgb(82, 133, 88)));
                                            ui.heading(egui::RichText::new(*name).size(19.0));
                                            ui.label(egui::RichText::new(*category).small().color(egui::Color32::from_rgb(105, 132, 105)));
                                            ui.label(*description);
                                            ui.add_space(3.0);
                                            if cfg!(target_os = "windows") && ui.add_sized([card_width - 44.0, 30.0], egui::Button::new("Install with winget")).clicked() {
                                                self.workspace_status = match workspace::install_freeware_app(package_id) {
                                                    Ok(()) => format!("Started the {name} installer. Follow the Windows installer prompts to finish."),
                                                    Err(e) => format!("Could not start installation: {e:#}. Use the official website instead."),
                                                };
                                            }
                                            if ui.add_sized([card_width - 44.0, 30.0], egui::Button::new("Official website ↗")).clicked() {
                                                if let Err(e) = workspace::open_url(url) { self.workspace_status = format!("Could not open download page: {e:#}"); }
                                            }
                                        });
                                },
                            );
                        }
                    });
                    if filtered.is_empty() { ui.label("No freeware apps match that search."); }
                    if !self.workspace_status.is_empty() { ui.label(&self.workspace_status); }
                    ui.weak("Official download links are available. Managed add-on installation, compatibility checks, and in-app launching are still future work.");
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
