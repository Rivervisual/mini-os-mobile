/* App Extension — Settings AOSP Completeness Sub-pages (on KADAR Phone Engine)
 * Sub-halaman: Privacy & permissions, Accessibility, Language & keyboard,
 * Default apps, Storage overview, Hotspot & tethering, SIM & mobile network, Factory reset.
 */
(function () {
  const RESET_ITEMS = ['Settings and Wi-Fi', 'Notes, tasks and contacts', 'Photos and files', 'Android apps (DockDroid)'];
  const TEXT_SCALES = [['100% (Default)', 14], ['115% (Large)', 16], ['130% (Largest)', 18]];

  function st(p) {
    if (!p._aosp) {
      p._aosp = {
        perm: '', locOn: true,
        perms: {
          Camera:   { ico: 'Camera',   sub: 'Take photos and video', apps: [['Camera', 'Always', 1], ['QR Scanner', 'While using', 1], ['Notes', 'Not allowed', 0], ['Browser', 'Not allowed', 0]] },
          Mic:      { ico: 'Mic',      sub: 'Record audio',          apps: [['Recorder', 'While using', 1], ['Phone', 'While using', 0], ['Camera', 'Not allowed', 0]] },
          Location: { ico: 'Location', sub: 'GPS and Wi-Fi location', apps: [['Maps', 'While using', 1], ['Weather', 'Not allowed', 0], ['Camera', 'Not allowed', 0]] },
          Storage:  { ico: 'Storage',  sub: 'Read and save files',   apps: [['Files', 'Allowed', 1], ['Photos', 'Allowed', 1], ['Music', 'Allowed', 1], ['Terminal', 'Not allowed', 0]] },
        },
        scale: 0, reduceMotion: false, highContrast: false,
        lang: 0, layout: 'QWERTY', suggest: true, vibrate: true, langStatus: '',
        resetItems: [1, 0, 0, 0], resetOp: 0, resetStatus: '',
        defaults: { browser: 'Brave', pdf: 'Files preview', music: 'Music', home: 'Start' }, defStatus: '',
        trashMb: 48, stgStatus: '',
        hsSub: '', hsField: '', hsDraft: '', hsWifi: true, hsUsb: true, hsSsid: 'Kadar-3S', hsPw: 'kadar2027', hsClients: 2, hsStatus: '',
        mobMode: 0, mobData: true, mobRoam: false, mobNet: 0, mobStatus: '',
      };
    }
    return p._aosp;
  }

  registerKadarExtension(
    { id: 'aosp_privacy', name: 'Settings · Privacy & permissions', icon: 'Shield', group: 'Settings AOSP Ekstensi', desc: 'Izin per kategori & lokasi GPS.' },
    {
      aosp_privacy() {
        const s = st(this);
        if (s.perm) {
          const info = s.perms[s.perm];
          const rows = info.apps.map(([name, note, on], i) =>
            toggle(name, on ? (note === 'Not allowed' ? 'Allowed' : note) : 'Not allowed', !!on, `data-a="aosp:papp.${i}"`)
          ).join('');
          return this.page(s.perm, info.sub, cap('Apps') + rows);
        }
        const cats = Object.entries(s.perms).map(([name, info]) => {
          const on = info.apps.filter(a => a[2]).length;
          return plain(info.ico, name, `${on} of ${info.apps.length} apps`, '', `data-a="aosp:pm.${name}"`);
        }).join('');
        return this.page('Privacy & permissions', 'App access and location',
          cap('Permissions') + cats + cap('Location') + toggle('Location access', 'GPS and Wi-Fi', s.locOn, 'data-a="aosp:loc"')
        );
      },

      aosp_a11y() {
        const s = st(this);
        const fs = TEXT_SCALES[s.scale][1];
        const boxStyle = `background:var(--card);border-radius:var(--r-petak);padding:12px;margin-bottom:4px;font-size:${fs}px;line-height:1.45;${s.highContrast ? 'outline:2px solid var(--fg);outline-offset:-2px' : ''}`;
        const sizeRows = TEXT_SCALES.map(([label], i) => single(label, s.scale === i, `data-a="aosp:sc.${i}"`)).join('');
        return this.page('Accessibility', 'Text size, motion and contrast',
          `<div style="${boxStyle}">Sample text adjusts to match your reading comfort across every screen</div>` +
          cap('Text size') + sizeRows +
          cap('Motion and contrast') +
          toggle('Reduce motion', 'Turns off transitions', s.reduceMotion, 'data-a="aosp:rm"') +
          toggle('High contrast', 'Stronger borders and text', s.highContrast, 'data-a="aosp:hc"')
        );
      },

      aosp_lang() {
        const s = st(this);
        return this.page('Language & keyboard', s.langStatus || 'System language and typing',
          cap('Language') +
          single('English', s.lang === 0, 'data-a="aosp:lg.0"') +
          single('Bahasa Indonesia', s.lang === 1, 'data-a="aosp:lg.1"') +
          cap('Keyboard') +
          plain('Keyboard', 'Layout', s.layout, '', 'data-a="aosp:klay"') +
          toggle('Word suggestions', 'Show top three words', s.suggest, 'data-a="aosp:ksg"') +
          toggle('Key vibration', 'Light tap while typing', s.vibrate, 'data-a="aosp:kvb"')
        );
      },

      aosp_defaults() {
        const s = st(this);
        const rows = [
          ['browser', 'Globe', 'Browser'],
          ['pdf', 'FileText', 'PDF viewer'],
          ['music', 'Media', 'Music player'],
          ['home', 'Home', 'Home screen'],
        ].map(([key, ic, label]) => plain(ic, label, s.defaults[key], '', `data-a="aosp:def.${key}"`)).join('');
        return this.page('Default apps', s.defStatus || 'Synced with Open With', cap('Defaults') + rows) +
          deck(btn('Reset defaults', { i: 'Undo', at: 'data-a="aosp:defreset"' }));
      },

      aosp_storage() {
        const s = st(this);
        const cats = [
          ['apps', 'Android apps', '1.9 GB', 24],
          ['photos', 'Photos', '1.4 GB', 18],
          ['videos', 'Videos', '590 MB', 10],
          ['docs', 'Documents', '126 MB', 4],
          ['trash', 'Trash', `${s.trashMb} MB`, s.trashMb > 0 ? 4 : 0],
        ];
        const rows = cats.map(([key, name, sz, pct]) => track(`${name}<small>${sz}</small>`, pct, 48, { n: 34, at: `data-a="aosp:stg.${key}"` })).join('');
        return `<div class="lay" data-d="sc"><div class="sc" data-h="460" style="top:96px;left:12px;right:12px;padding-bottom:16px">` +
          track(`${ico('Drive', 20)} Internal storage<small>34%</small>`, 34, 56, { n: 100 }) +
          cap('Categories') + rows +
          `</div></div><div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base)"><div class="hd">Storage<small>${esc(s.stgStatus || '10.8 of 32 GB used · 21.2 GB free')}</small></div></div>` +
          `<div class="foot" style="height:98px"></div>` +
          deck(btn('Open Files', { i: 'Files', at: 'data-a="open:files"' }) + holdBtn('Empty Trash', 'Trash', 'aosp:emptytrash'));
      },

      aosp_hotspot() {
        const s = st(this);
        if (s.hsSub === 'edit') {
          const label = s.hsField === 'ssid' ? 'Network name' : 'Password';
          const fill = Math.min(100, (s.hsDraft.length / 32) * 100);
          return `<div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base)"><div class="hd">${label}<small>Tap the field to type</small></div></div>` +
            `<div style="position:absolute;top:96px;left:12px;right:12px">${field(label, this.text() || '<span style="color:var(--ter)">Enter value</span>', fill, 'data-a="kb"')}</div>` +
            `<div class="deck" style="${this.kb ? 'bottom:294px' : ''}">${btn('Cancel', { i: 'Close', at: 'data-a="aosp:hscancel"' })}${btn('Save', { k: 'go', i: 'Check', at: 'data-a="aosp:hssave"', dis: !s.hsDraft.trim() })}</div>` +
            this.kbd();
        }
        const activeClients = s.hsWifi ? s.hsClients : 0;
        const pct = Math.round((activeClients / 8) * 100);
        const maskedPw = '•'.repeat(Math.min(12, Math.max(8, s.hsPw.length)));
        return this.page('Hotspot & tethering', s.hsStatus || 'Share mobile or USB network',
          toggle('Wi-Fi hotspot', s.hsWifi ? esc(s.hsSsid) : 'Off', s.hsWifi, 'data-a="aosp:hswifi"') +
          toggle('USB tethering', 'RNDIS 192.168.7.2', s.hsUsb, 'data-a="aosp:hsusb"') +
          cap('Hotspot') +
          plain('Wifi', 'Network name', esc(s.hsSsid), '', 'data-a="aosp:hsed.ssid"') +
          plain('Key', 'Password', maskedPw, '', 'data-a="aosp:hsed.pw"') +
          cap('Connected devices') +
          track(`${ico('Phone', 20)} ${activeClients} of 8 devices<small>${pct}%</small>`, pct, 56, { n: 34 })
        );
      },

      aosp_mobile() {
        const s = st(this);
        const modeBar = `<div style="position:absolute;z-index:4;left:12px;right:12px;bottom:92px;height:48px;display:flex;gap:6px">` +
          btn('SIM active', { k: s.mobMode === 0 ? 'on' : '', i: 'Phone', at: 'data-a="aosp:mobm.0"', st: 'height:48px' }) +
          btn('No modem', { k: s.mobMode === 1 ? 'on' : '', i: 'WifiOff', at: 'data-a="aosp:mobm.1"', st: 'height:48px' }) +
        `</div>`;
        const mainDeck = deck(btn('Refresh signal', { k: 'go', i: 'Refresh', at: 'data-a="aosp:mobref"' }));
        if (s.mobMode === 1) {
          return `<div class="hd">SIM &amp; mobile network<small>${esc(s.mobStatus || 'Modem offline')}</small></div>` +
            stateView('WifiOff', 'Cellular radio unavailable', 'No modem daemon is running. Wi-Fi and offline apps still work.') +
            modeBar + mainDeck;
        }
        return `<div class="lay" data-d="sc"><div class="sc" data-h="384" style="top:96px;left:12px;right:12px;padding-bottom:16px">` +
          toggle('Mobile data', 'Telkomsel 4G', s.mobData, 'data-a="aosp:mobd"') +
          toggle('Roaming', 'May add charges', s.mobRoam, 'data-a="aosp:mobr"') +
          cap('Preferred network') +
          single('4G (LTE)', s.mobNet === 0, 'data-a="aosp:mobn.0"') +
          single('3G', s.mobNet === 1, 'data-a="aosp:mobn.1"') +
          cap('Data used this month') +
          track(`${ico('Globe', 20)} 1.4 of 4.0 GB<small>35%</small>`, 35, 56, { n: 34 }) +
          `</div></div><div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base)"><div class="hd">SIM &amp; mobile network<small>${esc(s.mobStatus || 'Telkomsel · 4G LTE')}</small></div></div>` +
          `<div class="foot" style="height:152px"></div>` + modeBar + mainDeck;
      },

      aosp_reset() {
        const s = st(this);
        const noneSelected = !s.resetItems.some(Boolean);
        const rows = RESET_ITEMS.map((label, i) => multi(label, !!s.resetItems[i], `data-a="aosp:rit.${i}"`)).join('');
        const base = `<div class="lay" data-d="sc"><div class="sc" data-h="446" style="top:96px;left:12px;right:12px;padding-bottom:16px">${cap('What to reset')}${rows}</div></div>` +
          `<div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base)"><div class="hd">Factory reset<small>${esc(s.resetStatus || 'Cannot be undone once started')}</small></div></div>` +
          `<div class="foot" style="height:98px"></div>` +
          deck(btn('Reset selected', { k: 'go', i: 'Restart', dis: noneSelected, at: 'data-a="aosp:rask"' }));
        if (!s.resetOp) return base;
        return base + sheet(
          'Erase selected data?',
          'This cannot be undone. Hold Erase for a moment to confirm.',
          '',
          btn('Keep it', { i: 'Close', at: 'data-a="aosp:rno"' }) + holdBtn('Erase', 'Trash', 'aosp:rdo'),
          'aosp:rno',
          'Trash'
        );
      },

      do_aosp(v) {
        const s = st(this);
        if (v.startsWith('pm.')) { s.perm = v.slice(3); this.sy = 0; this.draw(); }
        else if (v.startsWith('papp.') && s.perm) { const r = s.perms[s.perm].apps[+v.slice(5)]; if (r) r[2] ^= 1; this.draw(); }
        else if (v === 'loc') { s.locOn = !s.locOn; this.draw(); }
        else if (v.startsWith('sc.')) { s.scale = +v.slice(3); this.draw(); }
        else if (v === 'rm') { s.reduceMotion = !s.reduceMotion; this.draw(); }
        else if (v === 'hc') { s.highContrast = !s.highContrast; this.draw(); }
        else if (v.startsWith('lg.')) { s.lang = +v.slice(3); this.draw(); }
        else if (v === 'ksg') { s.suggest = !s.suggest; this.draw(); }
        else if (v === 'kvb') { s.vibrate = !s.vibrate; this.draw(); }
        else if (v === 'klay') {
          this.ask({
            title: 'Keyboard layout', msg: 'Choose the arrangement used on screen',
            items: ['QWERTY', 'QWERTZ', 'AZERTY'].map(name => ['Keyboard', name, () => { s.layout = name; s.langStatus = `Layout: ${name}`; this.draw(); }, s.layout === name ? 'Active' : '']),
          });
        } else if (v.startsWith('def.')) {
          const key = v.slice(4);
          const opts = {
            browser: { title: 'Browser', ic: 'Globe', list: ['Brave', 'Firefox', 'WebView'] },
            pdf:     { title: 'PDF viewer', ic: 'FileText', list: ['Files preview', 'Document Viewer'] },
            music:   { title: 'Music player', ic: 'Media', list: ['Music', 'Files player'] },
            home:    { title: 'Home screen', ic: 'Home', list: ['Start', 'Minimal grid'] },
          }[key];
          if (opts) {
            this.ask({
              title: opts.title, msg: 'Choose the default app for this action.',
              items: opts.list.map(name => [opts.ic, name, () => { s.defaults[key] = name; s.defStatus = `${opts.title}: ${name}`; this.draw(); }, s.defaults[key] === name ? 'Active' : '']),
            });
          }
        } else if (v === 'defreset') { s.defaults = { browser: 'Brave', pdf: 'Files preview', music: 'Music', home: 'Start' }; s.defStatus = 'Defaults restored'; this.draw(); }
        else if (v.startsWith('stg.')) {
          const key = v.slice(4);
          const meta = { apps: ['Android apps', '1.9 GB used by DockDroid apps'], photos: ['Photos', '1.4 GB in /Photos'], videos: ['Videos', '590 MB in /Videos'], docs: ['Documents', '126 MB in /Documents'], trash: ['Trash', `${s.trashMb} MB waiting to be emptied`] }[key];
          if (meta) {
            const items = [['Files', 'Open in Files', () => this.act('open:files')]];
            if (key === 'trash' && s.trashMb > 0) items.push(['Trash', 'Empty Trash now', () => { s.trashMb = 0; s.stgStatus = 'Trash emptied (0 MB)'; this.draw(); }]);
            this.ask({ title: meta[0], msg: meta[1], items });
          }
        } else if (v === 'emptytrash') { s.trashMb = 0; s.stgStatus = 'Trash emptied (0 MB)'; this.draw(); }
        else if (v === 'hswifi') { s.hsWifi = !s.hsWifi; this.draw(); }
        else if (v === 'hsusb') { s.hsUsb = !s.hsUsb; this.draw(); }
        else if (v.startsWith('hsed.')) {
          s.hsField = v.slice(5); s.hsDraft = s.hsField === 'ssid' ? s.hsSsid : s.hsPw; s.hsSub = 'edit';
          this.cr = s.hsDraft.length; this.kbOn();
        } else if (v === 'hscancel') { s.hsSub = ''; this.kb = 0; this.draw(); }
        else if (v === 'hssave') {
          if (!s.hsDraft.trim()) return;
          if (s.hsField === 'ssid') s.hsSsid = s.hsDraft.trim(); else s.hsPw = s.hsDraft.trim();
          s.hsSub = ''; this.kb = 0; s.hsStatus = 'Hotspot updated'; this.draw();
        } else if (v.startsWith('mobm.')) { s.mobMode = +v.slice(5); s.mobStatus = ''; this.sy = 0; this.draw(); }
        else if (v === 'mobd') { s.mobData = !s.mobData; this.draw(); }
        else if (v === 'mobr') { s.mobRoam = !s.mobRoam; this.draw(); }
        else if (v.startsWith('mobn.')) { s.mobNet = +v.slice(5); this.draw(); }
        else if (v === 'mobref') { s.mobStatus = s.mobMode === 0 ? 'Signal refreshed' : 'No modem detected'; this.draw(); }
        else if (v.startsWith('rit.')) { const i = +v.slice(4); s.resetItems[i] ^= 1; this.draw(); }
        else if (v === 'rask') { if (s.resetItems.some(Boolean)) { s.resetOp = 1; this.draw(); this.rise(); } }
        else if (v === 'rno') { s.resetOp = 0; this.draw(); }
        else if (v === 'rdo') { s.resetOp = 0; s.resetStatus = 'Reset scheduled on next restart'; this.draw(); }
      },
    },
    {
      fld() {
        if (this.scr === 'aosp_hotspot' && this._aosp && this._aosp.hsSub === 'edit') {
          return { t: this._aosp.hsDraft, max: 32, put: x => { this._aosp.hsDraft = x; } };
        }
        return null;
      },
      enter() {
        if (this.scr === 'aosp_hotspot' && this._aosp && this._aosp.hsSub === 'edit') {
          this.do_aosp('hssave');
          return true;
        }
        return false;
      },
      back() {
        if (this.scr === 'aosp_privacy' && this._aosp && this._aosp.perm) {
          this._aosp.perm = ''; this.sy = 0; this.draw(); return true;
        }
        if (this.scr === 'aosp_hotspot' && this._aosp && this._aosp.hsSub === 'edit') {
          this._aosp.hsSub = ''; this.kb = 0; this.draw(); return true;
        }
        return false;
      },
    }
  );

  KADAR_EXT_SCREENS.push(
    { id: 'aosp_a11y',     name: 'Settings · Accessibility',     icon: 'Sliders',  group: 'Settings AOSP Ekstensi', desc: 'Ukuran teks 100/115/130%, kurangi animasi, kontras tinggi.' },
    { id: 'aosp_lang',     name: 'Settings · Language & keyboard', icon: 'Keyboard', group: 'Settings AOSP Ekstensi', desc: 'Bahasa sistem dan layout papan ketik.' },
    { id: 'aosp_defaults', name: 'Settings · Default apps',      icon: 'Layers',   group: 'Settings AOSP Ekstensi', desc: 'Sinkronisasi app bawaan dengan Open With.' },
    { id: 'aosp_storage',  name: 'Settings · Storage overview',  icon: 'Drive',    group: 'Settings AOSP Ekstensi', desc: 'Rincian kategori penyimpanan & kosongkan Trash.' },
    { id: 'aosp_hotspot',  name: 'Settings · Hotspot & tethering', icon: 'Wifi',   group: 'Settings AOSP Ekstensi', desc: 'Wi-Fi hotspot, USB RNDIS, edit SSID/sandi.' },
    { id: 'aosp_mobile',   name: 'Settings · SIM & mobile network', icon: 'Phone', group: 'Settings AOSP Ekstensi', desc: 'SIM aktif dan fallback no-modem.' },
    { id: 'aosp_reset',    name: 'Settings · Factory reset',     icon: 'Restart',  group: 'Settings AOSP Ekstensi', desc: 'Pilih ruang lingkup reset dengan tombol tahan 800 ms.' }
  );
})();
