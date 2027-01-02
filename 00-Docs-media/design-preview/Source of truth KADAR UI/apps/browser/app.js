/* App — Browser (Standalone Android Browser Launcher via DockDroid on KADAR Phone Engine) */
(function () {
  function st(p) {
    if (!p._br) p._br = { mode: 'ready', sheet: null, status: '' };
    return p._br;
  }

  registerKadarExtension(
    { id: 'browser', name: 'Browser', icon: 'Globe', group: 'Mini OS Ekstensi', desc: 'Launcher browser Android via DockDroid (Ready, Stopped, No browser).' },
    {
      browser() {
        const s = st(this);
        const sub = s.mode === 'ready'
          ? 'Ready · Brave'
          : s.mode === 'stopped'
            ? 'DockDroid is stopped'
            : 'No browser found';

        let body = '';
        let goBtn = '';
        if (s.mode === 'ready') {
          body = `<div style="position:absolute;left:12px;right:12px;top:112px">` +
            plain('Globe', 'Brave', 'Default Android browser', '64-bit') +
            plain('Android', 'DockDroid', 'Container running', '618 MB') +
          `</div>`;
          goBtn = btn('Open Brave', { k: 'go', i: 'ExternalLink', at: 'data-a="br:open"' });
        } else if (s.mode === 'stopped') {
          body = stateView('Android', 'DockDroid is stopped', 'Start Android runtime to open Brave.');
          goBtn = btn('Start and open', { k: 'go', i: 'Play', at: 'data-a="br:askboot"' });
        } else {
          body = stateView('Globe', 'No browser installed', 'Install Brave or Firefox from Aurora Store in Settings.');
          goBtn = btn('Open Android apps', { k: 'go', i: 'Settings', at: 'data-a="open:android_hub"' });
        }

        const tabs = `<div class="deck" style="bottom:92px">` +
          btn('', { k: s.mode === 'ready' ? 'on' : '', i: 'Globe', at: 'data-a="br:m.ready" aria-label="Ready"' }) +
          btn('', { k: s.mode === 'stopped' ? 'on' : '', i: 'Pause', at: 'data-a="br:m.stopped" aria-label="Stopped"' }) +
          btn('', { k: s.mode === 'none' ? 'on' : '', i: 'Store', at: 'data-a="br:m.none" aria-label="No browser"' }) +
        `</div>`;

        const bootSheet = s.sheet === 'boot'
          ? sheet(
              'Start DockDroid?',
              'Uses about 618 MB of RAM while it runs.',
              '',
              btn('Not now', { i: 'Close', at: 'data-a="br:no"' }) + btn('Start', { k: 'go', i: 'Play', at: 'data-a="br:boot"' }),
              'br:no',
              'Android'
            )
          : '';

        return `<div class="hd">Browser<small>${esc(s.status || sub)}</small></div>` + body + tabs + deck(goBtn) + bootSheet;
      },
      do_br(v) {
        const s = st(this);
        if (v.startsWith('m.')) {
          s.mode = v.slice(2);
          s.sheet = null;
          s.status = '';
          this.draw();
        } else if (v === 'askboot') {
          s.sheet = 'boot';
          this.draw();
          this.rise();
        } else if (v === 'no') {
          s.sheet = null;
          this.draw();
        } else if (v === 'open' || v === 'boot') {
          s.sheet = null;
          s.mode = 'ready';
          this.opt.dd = 1;
          this.act('open:brave');
        }
      },
    }
  );
})();
