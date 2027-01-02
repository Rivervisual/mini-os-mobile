/* App — Android Apps Hub (DockDroid Container & APKs on KADAR Phone Engine) */
(function () {
  const initialApps = () => [
    { id: 'brave', ico: 'Globe', name: 'Brave', pkg: 'com.brave.browser', size: '312 MB', ram: '248 MB', pinned: true },
    { id: 'aurora', ico: 'Store', name: 'Aurora Store', pkg: 'com.aurora.store', size: '18 MB', ram: '74 MB', pinned: false },
    { id: 'maps', ico: 'Maps', name: 'Organic Maps', pkg: 'app.organicmaps', size: '648 MB', ram: '196 MB', pinned: true },
    { id: 'mail', ico: 'Messages', name: 'Thunderbird', pkg: 'net.thunderbird.android', size: '142 MB', ram: '100 MB', pinned: false },
  ];

  function st(p) {
    if (!p._dd) p._dd = { sel: null, status: '', apps: initialApps() };
    return p._dd;
  }

  registerKadarExtension(
    { id: 'android_hub', name: 'Android apps (DockDroid)', icon: 'Android', group: 'Mini OS Ekstensi', desc: 'Kelola container DockDroid, RAM Android, daftar APK, Pin to Start, dan Hold Uninstall.' },
    {
      android_hub() {
        const s = st(this);
        const running = !!this.opt.dd;
        if (s.sel !== null) {
          const app = s.apps[s.sel];
          if (!app) {
            s.sel = null;
          } else {
            return `<div class="hd">${esc(app.name)}<small>${esc(s.status || app.pkg)}</small></div>` +
              `<div style="position:absolute;left:12px;right:12px;top:96px">` +
                plain('Storage', 'App and data', '', app.size) +
                plain('Memory', 'RAM in use', '', running ? app.ram : '0 MB') +
                toggle('Pin to Start', 'Show as a tile on Start', app.pinned, 'data-a="dd:pin"') +
                plain('Shield', 'Permissions', 'Network, Storage', '', 'data-a="dd:perm"') +
              `</div>` +
              deck(btn('Force stop', { i: 'Stop', at: 'data-a="dd:stop"' }) + holdBtn('Uninstall', 'Trash', 'dd:uninst'));
          }
        }

        const ramPct = running ? 34 : 0;
        const ramTxt = running ? '618 / 1843 MB' : '0 / 1843 MB';
        const rows = s.apps.length
          ? s.apps.map((app, i) =>
              plain(
                app.ico,
                esc(app.name),
                app.pinned ? 'Pinned to Start' : app.size,
                running ? app.ram : '0 MB',
                `data-a="dd:tap.${i}" data-l="dd:tap.${i}"`
              )
            ).join('')
          : stateView('Android', 'No Android apps', 'Open Files to install an APK.');

        return `<div class="lay" data-d="sc">` +
            `<div class="sc" data-h="516" style="top:96px;left:12px;right:12px;padding-bottom:24px">` +
              toggle('DockDroid', running ? 'Running · 618 MB' : 'Stopped', running, 'data-a="dd:tog"') +
              track(`${ico('Memory', 20)} Android RAM<small>${ramTxt}</small>`, ramPct, 56, { n: 34 }) +
              cap('Installed apps') +
              rows +
            `</div>` +
          `</div>` +
          `<div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base);z-index:2">` +
            `<div class="hd">Android apps<small>${esc(s.status || (running ? 'DockDroid running · 618 MB' : 'DockDroid stopped'))}</small></div>` +
          `</div>`;
      },
      do_dd(v) {
        const s = st(this);
        const uninstall = idx => {
          const app = s.apps[idx];
          if (!app) return;
          s.apps.splice(idx, 1);
          s.sel = null;
          s.status = `Uninstalled ${app.name}`;
          this.draw();
        };

        if (v === 'tog') {
          this.opt.dd ^= 1;
          s.status = this.opt.dd ? 'DockDroid started' : 'DockDroid stopped';
          this.draw();
        } else if (v.startsWith('tap.')) {
          const idx = +v.slice(4);
          const app = s.apps[idx];
          if (!app) return;
          if (!this.opt.dd) {
            s.sel = idx;
            s.status = '';
            this.sy = 0;
            this.draw();
            return;
          }
          this.ask({
            title: app.name,
            msg: app.pkg,
            items: [
              [app.ico, 'Open app', () => {
                if (ANDROID[app.id]) this.act('open:' + app.id);
                else { s.status = `${app.name} is open`; this.draw(); }
              }],
              ['Pin', app.pinned ? 'Unpin from Start' : 'Pin to Start', () => {
                app.pinned = !app.pinned;
                s.status = app.pinned ? 'Pinned to Start' : 'Unpinned from Start';
                this.draw();
              }],
              ['Info', 'App info', () => { s.sel = idx; s.status = ''; this.sy = 0; this.draw(); }],
              ['Stop', 'Force stop', () => { s.status = `Stopped ${app.name}`; this.draw(); }],
            ],
            hold: ['Uninstall', () => uninstall(idx)],
          });
        } else if (v === 'pin' && s.sel !== null) {
          const app = s.apps[s.sel];
          if (app) { app.pinned = !app.pinned; this.draw(); }
        } else if (v === 'perm') {
          s.status = 'Network and Storage allowed';
          this.draw();
        } else if (v === 'stop' && s.sel !== null) {
          const app = s.apps[s.sel];
          if (app) { s.status = `Stopped ${app.name}`; this.draw(); }
        } else if (v === 'uninst' && s.sel !== null) {
          uninstall(s.sel);
        }
      },
    },
    {
      back() {
        if (this.scr === 'android_hub' && this._dd && this._dd.sel !== null) {
          this._dd.sel = null;
          this._dd.status = '';
          this.draw();
          return true;
        }
        return false;
      },
    }
  );
})();
