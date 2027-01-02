//! Aksi navigasi, sistem, dan aplikasi.

use std::time::Instant;

use os_hal::service::HwCommand;

use crate::SystemAction;

use super::all_apps::letter_offset;
use super::anim::Rect;
use super::turnstile::TurnKind;
use super::gestures::GestureCommand;
use super::pin::PinMode;
use super::state::{Field, MiniAction, ScreenAct, MiniAppId, MiniPrefs, SettingsPage, TRACKS, WEATHER_CITIES};
use super::{LayerUse, MiniOs, Slide, Task, Transition};

impl MiniOs {
    pub(super) fn apply_gesture(&mut self, cmd: GestureCommand) {
        self.scroller.stop();
        match cmd {
            GestureCommand::None => {}
            GestureCommand::Unlock => self.unlock(),
            GestureCommand::GoHome => self.dispatch(MiniAction::GoHome),
            GestureCommand::OpenTaskSwitcher => self.open_tasks(),
            GestureCommand::ToggleQuickSettings => self.dispatch(MiniAction::ToggleQs),
            GestureCommand::OpenSearch => self.open_search(),
            GestureCommand::ToggleReach => self.reach = !self.reach,
            GestureCommand::NavBack => self.dispatch(MiniAction::NavBack),
            GestureCommand::ShowApps(v) => self.dispatch(MiniAction::ShowApps(v)),
            GestureCommand::EnterEditMode(i) => self.mulai_ubah(i),
            GestureCommand::Tumpuk(i, arah) => self.putar_tumpuk(i, arah),
        }
    }

    pub(super) fn unlock(&mut self) {
        if self.locked && self.prefs.lock_pin.is_some() {
            self.lock.target = 0.0;
            if self.pin.is_none() {
                self.open_pin(PinMode::Unlock);
            }
            return;
        }
        self.lift_curtain();
    }

    pub(super) fn lift_curtain(&mut self) {
        self.lock.target = -(self.height as f32);
        // HTML: `animateTilesIn()` berjalan bersamaan dengan tirai yang terangkat.
        if !self.in_apps && self.active_app.is_none() {
            self.start_turn(TurnKind::TilesIn, MiniAppId::Settings);
        }
    }

    pub(super) fn lock_now(&mut self) {
        self.close_overlays();
        if let Some(app) = self.active_app.take() {
            self.remember_task(app);
        }
        self.tasks_open = false;
        self.turn = None;
        self.locked = true;
        self.lock.set_immediate(0.0);
        self.snack = None;
        self.set_screen_off(true);
    }

    fn close_overlays(&mut self) {
        self.close_keyboard();
        self.cmd_query.clear();
        self.jump_open = false;
        self.modal = None;
        self.pin = None;
        self.content.viewer = None;
        self.kadar_tutup();
        self.gestures = Default::default();
    }

    pub(super) fn open_search(&mut self) {
        self.jump_open = false;
        self.modal = None;
        self.tasks_open = false;
        self.apps_stale = true;
        self.mulai_cari();
    }

    /// Buka Settings langsung di halaman `page`.
    pub(super) fn buka_setelan(&mut self, page: SettingsPage) {
        self.dispatch(MiniAction::OpenApp(MiniAppId::Settings));
        self.settings_stack.clear();
        self.masuk_setelan(page, false, 0.0);
    }

    /// Masukkan app ke urutan teratas Task View; thumbnail diambil pada render berikutnya.
    fn remember_task(&mut self, app: MiniAppId) {
        let pkg = if app == MiniAppId::Android { self.android.active_pkg.clone() } else { None };
        let title = pkg
            .as_ref()
            .and_then(|p| self.android.apps.iter().find(|a| &a.package == p).map(|a| a.name.clone()))
            .unwrap_or_else(|| app.title().to_string());
        let old = self.task_list.iter().position(|t| t.app == app && t.pkg == pkg);
        let (thumb, live, mut snapshot) = old
            .map(|i| self.task_list.remove(i))
            .map(|t| (t.thumb, t.live, t.snapshot))
            .unwrap_or_default();
        // Frame Android terakhir disimpan utuh agar membuka lagi terasa seperti app bawaan.
        if pkg.is_some() && self.android_fb_valid && self.android.launching_name.is_none() {
            snapshot.clone_from(&self.android_fb.pixels);
        }
        // Halaman sandi tidak dilanjutkan; kembali ke daftar jaringan.
        let page = self.settings_page;
        let stack = if app == MiniAppId::Settings { self.settings_stack.clone() } else { Vec::new() };
        self.task_list.insert(0, Task { app, pkg, title, thumb, live, snapshot, page, stack, pivot: self.app_pivot, scroll: self.app_scroll });
        self.task_list.truncate(8);
        self.pending_thumb = true;
    }

    fn tile_rect_of(&self, app: MiniAppId) -> Rect {
        self.tile_home
            .iter()
            .find(|r| self.tiles.get(r.0).is_some_and(|t| t.app == app))
            .map(|&(_, x, y, w, h)| Rect::new(x, y, w, h))
            .unwrap_or_else(|| Rect::new(self.width / 2 - 90, self.height / 2 - 160, 180, 320))
    }

    fn start_transition(&mut self, app: MiniAppId, from: Rect, to: Rect, alpha: (f32, f32), under_tasks: bool) {
        self.layer_use = LayerUse::None;
        self.slide = None;
        self.transition = Some(Transition { app, from, to, alpha, under_tasks, p: Self::ramp(), ready: false });
    }

    /// Indeks tile Start yang barusan diketuk untuk membuka `app`.
    fn launched_tile(&self, from: Rect) -> Option<usize> {
        if self.active_app.is_some() || self.in_apps || self.tasks_open {
            return None;
        }
        self.tile_home
            .iter()
            .find(|r| r.1 as f32 == from.x && r.2 as f32 == from.y)
            .map(|r| r.0)
    }

    pub(super) fn open_app(&mut self, app: MiniAppId, from: Rect, under_tasks: bool) {
        // Task yang baru ditutup masih di urutan pertama; ambil gambarnya sebelum ada task lain.
        self.flush_thumbnail();
        let tile = self.launched_tile(from);
        if !under_tasks && tile.is_none() {
            self.capture_under();
        }
        self.close_overlays();
        self.tasks_open = false;
        // Pindah langsung dari app lain (Search / Quick Settings): app lama tetap ada di Task View.
        if let Some(prev) = self.active_app.filter(|&p| p != app) {
            self.remember_task(prev);
        }
        self.active_app = Some(app);
        self.settings_page = SettingsPage::Root;
        self.settings_stack.clear();
        self.app_pivot = 0;
        self.app_scroll = 0;
        self.app_max_scroll = 0;
        if app == MiniAppId::Files {
            self.files.refresh();
        }
        if under_tasks {
            // Kartu Task View membesar; HTML tidak punya padanan untuk kartu.
            let full = self.full_rect();
            self.start_transition(app, from, full, (0.35, 1.0), true);
        } else {
            self.start_turn(tile.map_or(TurnKind::Open, TurnKind::Launch), app);
        }
    }

    /// Potret layar yang akan ditutup, kecuali jari sudah memutarnya. Harus sebelum keadaannya berubah.
    fn siapkan_tutup(&mut self) {
        if !self.dipotret && self.card_from.is_none() && !self.turn.as_ref().is_some_and(|t| t.jari.is_some()) {
            self.capture_closing();
            self.dipotret = true;
        }
    }

    fn mulai_tutup(&mut self, app: MiniAppId) {
        if std::mem::take(&mut self.dipotret) {
            self.start_turn(TurnKind::Close, app);
        }
    }

    fn close_app(&mut self) {
        let Some(app) = self.active_app else { return };
        if app == MiniAppId::Camera {
            self.system.camera_once = false;
        }
        self.siapkan_tutup();
        self.close_keyboard();
        self.remember_task(app);
        self.active_app = None;
        if let Some(from) = self.card_from {
            // Dilepas dari gesture: lanjutkan kartu yang sedang dipegang jari.
            let to = self.tile_rect_of(app);
            self.start_transition(app, from, to, (1.0, 0.0), false);
        } else {
            // Sama seperti `closeApp` di HTML: selalu kembali ke Start.
            self.in_apps = false;
            self.pager.set_immediate(0.0);
            self.mulai_tutup(app);
        }
        if app == MiniAppId::Android {
            // Sembunyikan permukaan Android; container tetap hidup untuk dibuka lagi.
            self.android.launching_name = None;
            self.resume_frame = None;
        }
    }

    pub(super) fn open_tasks(&mut self) {
        if self.locked || self.tasks_open {
            return;
        }
        let from = self.card_from;
        self.close_overlays();
        let app = self.active_app.take();
        if let Some(app) = app {
            self.remember_task(app);
        }
        self.tasks_open = true;
        self.task_lift = None;
        self.task_scroll.set_immediate(0.0);
        if let Some(app) = app {
            let from = from.unwrap_or_else(|| self.full_rect());
            let to = self.card_rect(0);
            self.start_transition(app, from, to, (1.0, 1.0), true);
        } else {
            self.mulai_masuk_tasks();
        }
    }

    fn open_task(&mut self, idx: usize) {
        if idx >= self.task_list.len() {
            return;
        }
        let from = self.card_rect(idx);
        let (app, pkg, title, page, stack, pivot, scroll) = {
            let t = &self.task_list[idx];
            (t.app, t.pkg.clone(), t.title.clone(), t.page, t.stack.clone(), t.pivot, t.scroll)
        };
        if app == MiniAppId::Android {
            match pkg {
                Some(pkg) => self.resume_android(pkg, title),
                None => self.android.active_pkg = None,
            }
        }
        self.open_app(app, from, true);
        if app == MiniAppId::Settings {
            self.settings_page = page;
            self.settings_stack = stack;
        }
        self.app_pivot = pivot;
        self.app_scroll = scroll;
        // Tinggi isi baru dihitung saat render; jangan jepit posisi gulir ke 0.
        self.app_max_scroll = scroll;
    }

    /// Buka app Android; bila sudah pernah terbuka, frame terakhirnya (sudah di-blur sekali)
    /// tampil selama dimuat dengan overlay persentase.
    fn resume_android(&mut self, pkg: String, name: String) {
        let w = self.android_fb.width as usize;
        let frame = self
            .task_list
            .iter()
            .find(|t| t.pkg.as_deref() == Some(pkg.as_str()) && !t.snapshot.is_empty())
            .map(|t| blur_once(&t.snapshot, w, 12));
        self.start_android(pkg, name);
        self.resume_frame = frame;
    }

    fn start_android(&mut self, pkg: String, name: String) {
        self.android.running = true;
        self.android_fb_valid = self.android_fb_valid && self.android.active_pkg.as_deref() == Some(pkg.as_str());
        self.android.active_pkg = Some(pkg.clone());
        self.android.pending_launch = Some(pkg);
        self.android.launching_name = Some(name);
        self.android.launch_elapsed = 0.0;
    }

    fn settings_transition(&mut self, page: SettingsPage, forward: bool, scroll_y: f32) {
        // Foto halaman lama dulu, baru ganti.
        let mut old = std::mem::replace(&mut self.layer_a, crate::canvas::Backbuffer::new(0, 0));
        self.draw_layer(&mut old, |os, l| {
            os.render_app(l, MiniAppId::Settings);
            os.status_bar(l);
        });
        self.layer_a = old;
        self.layer_use = LayerUse::Slide;
        self.slide = Some(Slide { forward, p: Self::ramp(), ready: false });
        self.masuk_setelan(page, !forward, scroll_y);
    }

    fn settings_go(&mut self, page: SettingsPage) {
        if self.active_app != Some(MiniAppId::Settings) || page == self.settings_page {
            return;
        }
        let prev = self.settings_page;
        let prev_scroll = self.kadar_gulir;
        if page == SettingsPage::Root {
            self.settings_stack.clear();
            self.settings_transition(SettingsPage::Root, false, 0.0);
            return;
        }
        if self.settings_stack.last().map(|r| r.page) != Some(prev) {
            self.settings_stack.push(super::RouteState { page: prev, scroll_y: prev_scroll });
        }
        self.settings_transition(page, true, 0.0);
    }

    fn settings_back(&mut self) {
        if self.active_app != Some(MiniAppId::Settings) {
            return;
        }
        let prev = self.settings_stack.pop().unwrap_or(super::RouteState { page: SettingsPage::Root, scroll_y: 0.0 });
        self.settings_transition(prev.page, false, prev.scroll_y);
    }

    fn masuk_setelan(&mut self, page: SettingsPage, is_back: bool, scroll_y: f32) {
        self.close_keyboard();
        self.settings_page = page;
        self.kadar_gulir = scroll_y;
        self.app_scroll = 0;
        self.app_max_scroll = 0;
        match page {
            SettingsPage::Wifi if self.wifi => self.send_hw(HwCommand::ScanWifi),
            SettingsPage::Find if !is_back => {
                self.cmd_query.clear();
                self.open_keyboard(Field::Search);
            }
            SettingsPage::Android
            | SettingsPage::AppsHub
            | SettingsPage::AllApps
            | SettingsPage::DefaultApps => self.android.refresh_apps(),
            SettingsPage::About | SettingsPage::Saver | SettingsPage::Memory => self.stats.refresh(self.started),
            SettingsPage::Storage => self.storage_info = super::settings::read_storage(),
            SettingsPage::Backup => self.ukur_cadangan(),
            _ => {}
        }
    }

    fn set_wifi(&mut self, on: bool) {
        self.wifi = on;
        self.send_hw(HwCommand::SetWifi(on));
        if on {
            self.airplane = false;
            self.send_hw(HwCommand::ScanWifi);
        }
    }

    pub(super) fn dispatch(&mut self, action: MiniAction) {
        use MiniAction as A;
        self.dirty = true;
        let tap = self.tap_rect.unwrap_or_else(|| Rect::new(self.width / 2 - 90, self.height / 2 - 160, 180, 320));
        match action {
            A::Belum(nama) => self.belum(nama),
            A::Fungsi(f, n) => f(self, n),
            A::Opsi(kunci, n) => {
                self.prefs.kv.insert(format!("opsi.{kunci}"), n.to_string());
            }
            A::Layar(nama, aksi) => self.ketuk_layar(nama, aksi),
            A::OpenApp(MiniAppId::Browser) => match self.android.apps.iter().position(|a| is_browser(&a.package)) {
                Some(i) => self.dispatch(A::AndroidLaunch(i)),
                None => {
                    self.android.refresh_apps();
                    self.show_toast("Install a browser first");
                }
            },
            A::OpenApp(app) => {
                if app == MiniAppId::SystemInfo {
                    self.stats.refresh(self.started);
                }
                if app == MiniAppId::Android {
                    if self.active_app == Some(MiniAppId::Android) && self.android.active_pkg.is_some() {
                        self.remember_task(MiniAppId::Android);
                    }
                    self.android.active_pkg = None;
                    self.android.refresh_apps();
                }
                self.open_app(app, tap, false);
                self.app_opened(app);
            }
            A::NavBack if self.modal.is_some() => self.modal = None,
            A::NavBack if self.pin.is_some() => self.pin = None,
            A::NavBack if self.content.viewer.is_some() => self.content.viewer = None,
            A::ViewPicture(i) => self.view_picture(i),
            A::CloseViewer => self.content.viewer = None,
            A::ToggleSection(i) => self.content.collapsed ^= 1 << i,
            A::Screen(act) => {
                if matches!(act, ScreenAct::AllowCamera | ScreenAct::AllowCameraOnce | ScreenAct::DenyCamera | ScreenAct::ShareCopy | ScreenAct::ShareTask) {
                    self.modal = None;
                }
                self.screen_action(act);
            }
            A::ToggleQuiet => {
                self.prefs.quiet = match self.prefs.quiet {
                    Some(_) => None,
                    None => Some((22, 6)),
                };
            }
            A::RangeMode => {
                self.system.range = match self.system.range {
                    Some(_) => None,
                    None => Some((0, 0)),
                };
            }
            A::PlacesDrawer => self.open_places(),
            A::GoFolder(i) => self.go_place(i),
            A::ChartTip(i) => self.content.chart_tip = (self.content.chart_tip != Some(i)).then_some(i),
            A::PinSet => {
                let mode = if self.prefs.lock_pin.is_some() { PinMode::VerifyChange } else { PinMode::New };
                self.open_pin(mode);
            }
            A::PinRemove => self.open_pin(PinMode::VerifyRemove),
            A::ClearNotes => self.clear_notes(),
            A::Edit(op) => self.edit(op),
            A::NavBack => {
                if self.kadar_kembali() {
                    return;
                }
                if matches!(self.kb_field, Some(Field::Terminal | Field::Note | Field::NewTask)) || self.kb_field.is_some() {
                    self.close_keyboard();
                } else if self.jump_open {
                    self.jump_open = false;
                } else if self.tasks_open {
                    self.dispatch(A::GoHome);
                } else if self.active_app == Some(MiniAppId::Settings) && self.settings_page != SettingsPage::Root {
                    self.settings_back();
                } else if self.active_app == Some(MiniAppId::Files) && self.files.go_up() {
                    self.app_scroll = 0;
                } else if self.active_app.is_some() {
                    self.close_app();
                } else if self.edit_mode {
                    self.edit_mode = false;
                } else if self.in_apps {
                    self.dispatch(A::ShowApps(false));
                } else if self.reach {
                    self.reach = false;
                }
            }
            A::GoHome => {
                if self.locked {
                    self.rapikan_tumpuk();
                    return;
                }
                if self.active_app.is_some() || self.tasks_open {
                    self.siapkan_tutup();
                }
                self.close_overlays();
                self.edit_mode = false;
                if self.active_app.is_some() {
                    self.close_app();
                } else if std::mem::take(&mut self.tasks_open) {
                    self.mulai_tutup(MiniAppId::Settings);
                    self.pager.set_immediate(0.0);
                } else if !self.in_apps {
                    // sudah di Start: seperti mockup, tidak ada yang berputar
                    self.start_scroll = 0;
                }
                self.in_apps = false;
                self.pager.target = 0.0;
            }
            A::ShowApps(v) => {
                self.close_keyboard();
                self.cmd_query.clear();
                self.apps_stale |= v;
                self.in_apps = v;
                self.jump_open = false;
                self.pager.target = if v { 1.0 } else { 0.0 };
            }
            A::EnterEdit => self.edit_mode = true,
            A::ExitEdit => self.edit_mode = false,
            A::TileUnpin(i) => self.unpin_tile(i),
            A::TileResize(i) if i < self.tiles.len() => self.tiles[i].size = self.tiles[i].size.next(),
            A::TileMoveUp(i) if i > 0 && i < self.tiles.len() => self.tiles.swap(i, i - 1),
            A::TileMoveDown(i) if i + 1 < self.tiles.len() => self.tiles.swap(i, i + 1),
            A::Lock => self.lock_now(),
            A::Unlock => self.unlock(),
            A::ToggleQs => {
                self.close_keyboard();
                self.buka_panel();
            }
            A::ToggleReach => self.reach = !self.reach,
            A::ToggleThumbMap => self.thumb_map = !self.thumb_map,
            A::CloseOverlays => {
                self.close_keyboard();
                self.jump_open = false;
            }
            A::HideToast => self.toast = None,
            A::OpenJumpGrid => self.jump_open = true,
            A::JumpToLetter(c) => {
                self.jump_open = false;
                self.apps_scroll = letter_offset(c, &self.android.apps).min(self.apps_max_scroll);
            }

            A::TaskOpen(i) => self.open_task(i),
            A::TaskClose(i) => self.close_task(i),
            A::TaskCloseAll => self.tutup_semua_task(),

            A::ToggleTheme => self.prefs.ui.theme = self.prefs.ui.theme.toggle(),
            A::ToggleTileStyle => self.prefs.ui.tile_style = self.prefs.ui.tile_style.toggle(),
            A::SetAccent(a) => {
                self.prefs.ui.custom_hue = None;
                self.prefs.ui.accent = a;
            }
            A::SetWallpaper(w) => self.prefs.ui.wallpaper = w,
            A::SetIconMode(m) => {
                self.prefs.icon_mode = m;
                self.icons.reconfigure(m, self.prefs.stroke);
            }
            A::SetStroke(s) => {
                self.prefs.stroke = s;
                self.icons.reconfigure(self.prefs.icon_mode, s);
            }
            A::ToggleSpeed => self.prefs.speed = self.prefs.speed.toggle(),

            A::ToggleWifi => self.set_wifi(!self.wifi),
            A::ToggleBt => {
                self.bt = !self.bt;
                self.send_hw(HwCommand::SetBluetooth(self.bt));
            }
            A::ToggleFocus => self.focus = !self.focus,
            A::ToggleAirplane => {
                self.airplane = !self.airplane;
                if self.airplane {
                    self.wifi = false;
                    self.bt = false;
                }
                self.send_hw(HwCommand::SetAirplane(self.airplane));
            }
            A::ToggleFlashlight => {
                if self.hw.has_flashlight {
                    self.flashlight = !self.flashlight;
                    self.send_hw(HwCommand::SetFlashlight(self.flashlight));
                } else {
                    self.show_toast("This phone has no torch");
                }
            }
            A::ToggleMute => {
                self.prefs.muted = !self.prefs.muted;
                self.send_hw(HwCommand::SetMute(self.prefs.muted));
                self.tampilkan_volume();
            }
            A::ToggleClock24 => self.prefs.clock_24h = !self.prefs.clock_24h,
            A::SetTz(h) => self.prefs.tz_hours = h,
            A::SetTimeout(s) => self.prefs.timeout_secs = s,
            A::SetTextScale(s) => {
                self.prefs.text_scale = s;
                self.fonts.text_scale = s;
            }
            A::ToggleBoldText => {
                self.prefs.bold_text = !self.prefs.bold_text;
                self.fonts.set_bold(self.prefs.bold_text);
            }
            A::ToggleWideSpacing => {
                self.prefs.wide_spacing = !self.prefs.wide_spacing;
                self.fonts.wide = self.prefs.wide_spacing;
            }
            A::ToggleHighContrast => self.prefs.ui.high_contrast = !self.prefs.ui.high_contrast,
            A::Settings(page) => {
                if self.active_app != Some(MiniAppId::Settings) {
                    self.open_app(MiniAppId::Settings, tap, false);
                    if page != SettingsPage::Root {
                        self.settings_stack.clear();
                        self.masuk_setelan(page, false, 0.0);
                    }
                } else {
                    self.settings_go(page);
                }
            }
            A::WifiScan => {
                self.content.scan_at = Some(Instant::now());
                self.hw.wifi_status_msg = "Scanning Wi-Fi...".into();
                self.send_hw(HwCommand::ScanWifi);
            }
            A::WifiPick(i) => {
                if let Some(net) = self.hw.wifi_networks.get(i).cloned() {
                    if self.hw.wifi_connected_ssid.as_deref() == Some(net.ssid.as_str()) {
                        return self.lembar_wifi(&net);
                    }
                    // Jaringan tersimpan langsung disambung; sandi diminta lagi bila percobaan tadi gagal.
                    let saved = self.hw.saved_wifi.contains(&net.ssid);
                    let failed = self.hw.wifi_failed.as_ref() == Some(&net.ssid);
                    if net.secured && (!saved || failed) {
                        self.minta_sandi_wifi(net.ssid);
                    } else {
                        self.hw.wifi_status_msg = format!("Connecting to {}...", net.ssid);
                        self.send_hw(HwCommand::ConnectWifi { ssid: net.ssid, password: String::new() });
                    }
                }
            }
            A::WifiDisconnect => self.send_hw(HwCommand::DisconnectWifi),
            A::WifiForget => {
                if self.confirmed(action) {
                    if let Some(ssid) = self.hw.wifi_connected_ssid.clone() {
                        self.send_hw(HwCommand::ForgetWifi { ssid });
                    }
                }
            }
            A::BtScan => {
                if !self.bt {
                    self.bt = true;
                    self.send_hw(HwCommand::SetBluetooth(true));
                }
                self.hw.bt_scanning = true;
                self.hw.bt_status_msg = "Scanning Bluetooth...".into();
                self.send_hw(HwCommand::ScanBt);
            }
            A::BtPick(i) => {
                if let Some(dev) = self.hw.bt_devices.get(i).cloned() {
                    if dev.paired {
                        self.lembar_bt(i, &dev);
                    } else {
                        self.hw.bt_status_msg = format!("Pairing with {}...", dev.display_name());
                        self.show_toast(format!("Pairing with {}...", dev.display_name()));
                        self.send_hw(HwCommand::PairBt { mac: dev.mac });
                    }
                }
            }
            A::BtConnect(i) => {
                if let Some(dev) = self.hw.bt_devices.get(i).cloned() {
                    self.hw.bt_status_msg = format!("Connecting to {}...", dev.display_name());
                    self.send_hw(HwCommand::ConnectBt { mac: dev.mac });
                }
            }
            A::BtDisconnect(i) => {
                if let Some(dev) = self.hw.bt_devices.get(i).cloned() {
                    self.send_hw(HwCommand::DisconnectBt { mac: dev.mac });
                }
            }
            A::BtRemove(i) => {
                if let Some(dev) = self.hw.bt_devices.get(i).cloned() {
                    self.send_hw(HwCommand::RemoveBt { mac: dev.mac });
                }
            }
            A::ModalConfirm => self.modal_confirm(),
            A::ModalClose => self.modal = None,
            A::ModalItem(i) => self.modal_item(i),
            A::Pin(app) => self.pin_app(app),
            A::Unpin(app) => {
                if let Some(i) = self.tiles.iter().position(|t| t.app == app) {
                    self.unpin_tile(i);
                }
            }
            A::Undo => self.undo(),
            A::Focus(f) => self.open_keyboard(f),
            A::TermRun(i) => {
                self.close_keyboard();
                self.term.run_preset(usize::from(i));
            }
            A::TermStop => self.term.stop(),
            A::TermClear => self.term.clear(),
            A::ResetSettings => {
                if self.confirmed(action) {
                    // PIN tidak ikut di-reset.
                    self.prefs = MiniPrefs { lock_pin: self.prefs.lock_pin, ..MiniPrefs::default() };
                    self.susunan_bawaan();
                    self.icons.reconfigure(self.prefs.icon_mode, self.prefs.stroke);
                    self.show_toast("Settings are back to default");
                }
            }
            A::Reboot => {
                if self.confirmed(action) {
                    self.save_if_changed();
                    self.sys_action = SystemAction::Reboot;
                }
            }
            A::Poweroff => {
                if self.confirmed(action) {
                    self.save_if_changed();
                    self.sys_action = SystemAction::Poweroff;
                }
            }

            A::SetPivot(p) => {
                self.app_pivot = p;
                self.app_scroll = 0;
            }
            A::AndroidLaunch(i) => {
                if let Some(app) = self.android.apps.get(i).cloned() {
                    // Bisa dipanggil dari All Apps / Search, bukan hanya dari daftar Android.
                    self.capture_under();
                    self.close_overlays();
                    if let Some(prev) = self.active_app {
                        if prev != MiniAppId::Android || self.android.active_pkg.is_some() {
                            self.remember_task(prev);
                        }
                    }
                    self.tasks_open = false;
                    self.active_app = Some(MiniAppId::Android);
                    self.app_scroll = 0;
                    self.app_pivot = 0;
                    self.resume_android(app.package, app.name);
                    self.start_turn(TurnKind::Open, MiniAppId::Android);
                }
            }
            A::AndroidToggle => {
                self.android.toggle();
                if !self.android.running {
                    self.android_fb_valid = false;
                    self.task_list.retain(|t| t.pkg.is_none());
                }
            }
            A::AndroidCycleRam => self.android.cycle_ram(),
            A::AndroidRefresh => self.android.refresh_apps(),
            A::FilesOpen(i) => {
                match self.files.entries.get(i).filter(|e| !e.is_dir).map(|e| self.files.current_dir.join(&e.name)) {
                    Some(p) => self.buka_berkas(p),
                    None => self.files.open_idx(i),
                }
            }
            A::Diam | A::TahanHapus => {}
            A::FilesSort(n) => {
                // petak selalu menurut besar, jadi memilih urutan menampilkan daftar
                let urut = super::kadar::files::URUT[usize::from(n) % 3];
                self.prefs.kv.insert("files.urut".into(), urut.into());
                self.prefs.kv.insert("files.daftar".into(), "1".into());
                self.kadar_gulir = 0.0;
            }
            A::FilesUp => {
                self.files.go_up();
                self.app_scroll = 0;
            }
            A::MediaToggle => self.media_playing = !self.media_playing,
            A::MediaPrev => {
                self.track_idx = (self.track_idx + TRACKS.len() - 1) % TRACKS.len();
                self.media_prog = 0.0;
            }
            A::MediaNext => {
                self.track_idx = (self.track_idx + 1) % TRACKS.len();
                self.media_prog = 0.0;
            }
            A::TaskToggle(i) if i < self.tasks.len() => self.tasks[i].done = !self.tasks[i].done,
            A::HealthSteps => self.steps += 500,
            A::WeatherNextCity => self.city_idx = (self.city_idx + 1) % WEATHER_CITIES.len(),
            A::WeatherToggleUnit => self.weather_f = !self.weather_f,
            A::PhoneKey(c) => {
                if self.phone_num.len() < 18 {
                    self.phone_num.push(c);
                }
            }
            A::PhoneDelete => {
                self.phone_num.pop();
            }
            A::PhoneCall => {
                if self.phone_num.is_empty() {
                    self.show_toast("Type a number first");
                } else {
                    self.mulai_bicara(self.phone_num.clone(), crate::apps::riwayat::Jenis::Keluar);
                }
            }
            A::PhoneRedial(i) => {
                if let Some(p) = self.riwayat().get(i) {
                    self.phone_num = p.nomor.clone();
                    self.app_pivot = 0;
                }
            }
            _ => {}
        }
    }
}

/// Blur Gaussian halus satu kali saat app dibuka (3-pass separable box blur, bukan mosaic).
/// Dijalankan sekali saat tap buka app (0 ms di loop render/gambar).
fn blur_once(src: &[u32], width: usize, radius: usize) -> Vec<u32> {
    if width == 0 || radius == 0 || src.is_empty() {
        return src.to_vec();
    }
    let height = src.len() / width;
    if height == 0 {
        return src.to_vec();
    }
    let mut a = src.to_vec();
    let mut b = vec![0u32; src.len()];
    let r = radius.min(width.saturating_sub(1)).min(height.saturating_sub(1));
    if r == 0 {
        return a;
    }
    for _ in 0..3 {
        box_blur_h(&a, &mut b, width, height, r);
        box_blur_v(&b, &mut a, width, height, r);
    }
    a
}

fn box_blur_h(src: &[u32], dst: &mut [u32], w: usize, h: usize, r: usize) {
    let win = (2 * r + 1) as u32;
    for y in 0..h {
        let row = y * w;
        let (mut sr, mut sg, mut sb) = (0u32, 0u32, 0u32);
        let first = src[row];
        let (fr, fg, fb) = ((first >> 16) & 0xFF, (first >> 8) & 0xFF, first & 0xFF);
        sr += fr * (r as u32 + 1);
        sg += fg * (r as u32 + 1);
        sb += fb * (r as u32 + 1);
        for x in 1..=r {
            let p = src[row + x.min(w - 1)];
            sr += (p >> 16) & 0xFF;
            sg += (p >> 8) & 0xFF;
            sb += p & 0xFF;
        }
        for x in 0..w {
            dst[row + x] = 0xFF00_0000 | ((sr / win) << 16) | ((sg / win) << 8) | (sb / win);
            let out_p = src[row + x.saturating_sub(r)];
            let in_p = src[row + (x + r + 1).min(w - 1)];
            sr = sr + ((in_p >> 16) & 0xFF) - ((out_p >> 16) & 0xFF);
            sg = sg + ((in_p >> 8) & 0xFF) - ((out_p >> 8) & 0xFF);
            sb = sb + (in_p & 0xFF) - (out_p & 0xFF);
        }
    }
}

fn box_blur_v(src: &[u32], dst: &mut [u32], w: usize, h: usize, r: usize) {
    let win = (2 * r + 1) as u32;
    for x in 0..w {
        let (mut sr, mut sg, mut sb) = (0u32, 0u32, 0u32);
        let first = src[x];
        let (fr, fg, fb) = ((first >> 16) & 0xFF, (first >> 8) & 0xFF, first & 0xFF);
        sr += fr * (r as u32 + 1);
        sg += fg * (r as u32 + 1);
        sb += fb * (r as u32 + 1);
        for y in 1..=r {
            let p = src[y.min(h - 1) * w + x];
            sr += (p >> 16) & 0xFF;
            sg += (p >> 8) & 0xFF;
            sb += p & 0xFF;
        }
        for y in 0..h {
            dst[y * w + x] = 0xFF00_0000 | ((sr / win) << 16) | ((sg / win) << 8) | (sb / win);
            let out_p = src[y.saturating_sub(r) * w + x];
            let in_p = src[(y + r + 1).min(h - 1) * w + x];
            sr = sr + ((in_p >> 16) & 0xFF) - ((out_p >> 16) & 0xFF);
            sg = sg + ((in_p >> 8) & 0xFF) - ((out_p >> 8) & 0xFF);
            sb = sb + (in_p & 0xFF) - (out_p & 0xFF);
        }
    }
}

/// Browser Android yang dikenal; tile Browser membuka yang pertama terpasang.
fn is_browser(package: &str) -> bool {
    const KNOWN: [&str; 7] = [
        "com.brave.browser", "org.mozilla.firefox", "org.mozilla.fennec_fdroid", "com.android.chrome",
        "org.chromium.chrome", "org.lineageos.jelly", "com.android.browser",
    ];
    KNOWN.contains(&package)
}
