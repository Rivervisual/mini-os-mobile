/* App — Terminal (Standalone Native Mini OS Shell on KADAR Phone Engine) */
(function () {
  const simOut = cmd => {
    const t = cmd.trim();
    if (!t) return [];
    if (t === 'uname -a') return ['Linux mi8937 4.19.325 aarch64 GNU/Linux'];
    if (t === 'free -m') return ['Mem: 1843 total, 618 used, 1225 free', 'Swap: 512 total, 0 used, 512 free'];
    if (t.startsWith('ping')) return ['PING 1.1.1.1: 56 data bytes', '64 bytes: icmp_seq=1 ttl=57 time=21.4 ms', '64 bytes: icmp_seq=2 ttl=57 time=19.8 ms', '64 bytes: icmp_seq=3 ttl=57 time=22.1 ms'];
    if (t === 'clear') return null;
    if (t === 'exit') return false;
    return [`sh: ${t}: command completed (exit 0)`];
  };

  function st(p) {
    if (!p._term) {
      p._term = {
        cmd: '',
        ended: false,
        status: '',
        lines: [
          '$ uname -a',
          'Linux mi8937 4.19.325 aarch64 GNU/Linux',
          '$ free -m',
          'Mem: 1843 total, 618 used, 1225 free',
        ],
      };
    }
    return p._term;
  }

  function runCmd(p, raw) {
    const s = st(p);
    const cmd = String(raw || '').trim();
    if (!cmd) return;
    const out = simOut(cmd);
    if (out === null) s.lines = [];
    else if (out === false) { s.ended = true; p.kb = 0; }
    else s.lines.push(`$ ${cmd}`, ...out);
    s.cmd = '';
    p.cr = 0;
    p.draw();
    const log = p.v.querySelector('.term-log');
    if (log) log.scrollTop = log.scrollHeight;
  }

  registerKadarExtension(
    { id: 'terminal', name: 'Terminal', icon: 'Cpu', group: 'Mini OS Ekstensi', desc: 'Shell lokal native Mini OS dengan keyboard prediktif KADAR dan preset perintah cepat.' },
    {
      terminal() {
        const s = st(this);
        const topBar = `<div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base);z-index:2">` +
          `<div class="hd">Terminal<small>sh · /root · ${s.ended ? 'Exited' : (s.status || 'Idle')}</small></div>` +
          head('List', 'Quick commands', 'term:presets') +
        `</div>`;

        if (s.ended) {
          return topBar +
            stateView('Error', 'Shell session ended', 'Process exited with status 0.') +
            deck(btn('Restart shell', { k: 'go', i: 'Restart', at: 'data-a="term:restart"' }));
        }

        const logBottom = this.kb ? 350 : 98;
        const log = `<div class="term-log" style="position:absolute;left:12px;right:12px;top:96px;bottom:${logBottom}px">` +
          (s.lines.length ? s.lines.map(esc).join('\n') : '<span style="color:var(--ter)">Ready</span>') +
        `</div>`;

        const deckSt = this.kb ? 'bottom:288px;height:50px' : '';
        const btnH = this.kb ? 'height:50px;' : '';
        const inputBtn = `<button class="k f1" data-a="kb" aria-label="Command input" style="${btnH}justify-content:flex-start;padding:0 12px;overflow:hidden;white-space:nowrap">` +
          `<span style="color:var(--acc)">$</span>&nbsp;` +
          (s.cmd || this.kb ? this.text() : `<span style="color:var(--ter)">Enter command</span>`) +
        `</button>`;
        const iconBtn = (i, label, at, go) =>
          `<button class="k ${go ? 'go' : ''}" data-a="${at}" aria-label="${esc(label)}" style="${btnH}min-width:44px;width:44px">${ico(i, 20)}</button>`;

        return topBar +
          log +
          `<div class="deck" style="${deckSt}">` +
            inputBtn +
            iconBtn('Copy', 'Copy output', 'term:copy', false) +
            iconBtn('Trash', 'Clear log', 'term:clear', false) +
            iconBtn('Play', 'Run command', 'term:run', true) +
          `</div>` +
          this.kbd();
      },
      do_term(v) {
        const s = st(this);
        if (v === 'presets') {
          return this.ask({
            title: 'Quick commands',
            msg: 'Run a preset in the local shell.',
            items: [
              ['Cpu', 'uname -a', () => runCmd(this, 'uname -a')],
              ['Memory', 'free -m', () => runCmd(this, 'free -m')],
              ['Globe', 'ping -c 3 1.1.1.1', () => runCmd(this, 'ping -c 3 1.1.1.1')],
              ['Error', 'End session (demo)', () => { s.ended = true; this.kb = 0; this.draw(); }],
            ],
          });
        }
        if (v === 'copy') {
          this.clips.unshift([s.lines.slice(-4).join('\n'), 0, 0]);
          s.status = 'Copied';
          this.draw();
        } else if (v === 'clear') {
          s.lines = [];
          s.status = '';
          this.draw();
        } else if (v === 'run') {
          if (s.cmd.trim()) { this.kb = 0; runCmd(this, s.cmd); }
          else this.kbOn();
        } else if (v === 'restart') {
          s.ended = false;
          s.cmd = '';
          s.lines = ['$ sh', 'Session restarted'];
          this.draw();
        }
      },
    },
    {
      fld() {
        if (this.scr !== 'terminal') return null;
        const s = st(this);
        return { t: s.cmd, max: 120, put: x => { s.cmd = x; } };
      },
      enter() {
        if (this.scr !== 'terminal') return false;
        this.kb = 0;
        runCmd(this, st(this).cmd);
        return true;
      },
    }
  );
})();
