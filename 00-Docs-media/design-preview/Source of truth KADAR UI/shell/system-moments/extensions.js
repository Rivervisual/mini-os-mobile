/* Shell Extensions — Emergency Call, USB Connection Sheet, Screen Record (on KADAR Phone Engine) */
(function () {
  const KEYPAD = [
    ['1', ''], ['2', 'ABC'], ['3', 'DEF'],
    ['4', 'GHI'], ['5', 'JKL'], ['6', 'MNO'],
    ['7', 'PQRS'], ['8', 'TUV'], ['9', 'WXYZ'],
    ['*', ''], ['0', '+'], ['#', ''],
  ];
  const USB_MODES = ['Charging only', 'File transfer (MTP)', 'USB tethering (RNDIS)'];
  const USB_SHORT = ['Charging', 'File transfer', 'RNDIS'];

  function st(p) {
    if (!p._sysext) {
      p._sysext = {
        emNum: '', emCall: '', emLbl: '', emT0: 0, emNote: '',
        usbMode: 0, usbOp: 1, usbStatus: '',
        srRec: false, srPaused: false, srAudio: 0, srTouch: true, srStatus: '',
      };
    }
    return p._sysext;
  }

  registerKadarExtension(
    { id: 'emergency', name: 'Emergency call', icon: 'Phone', group: 'Shell Ekstensi', desc: 'Panggilan darurat dari Lock Screen (112, 119, ICE) tanpa buka PIN.' },
    {
      emergency() {
        const s = st(this);
        if (s.emCall) {
          const el = Math.max(0, Math.floor((Date.now() - s.emT0) / 1000));
          const body = `<div class="hd">Emergency call<small>No SIM needed · Connected</small></div>` +
            `<div style="position:absolute;left:24px;right:24px;top:176px;text-align:center">` +
              `<span style="display:flex;justify-content:center;margin-bottom:16px">${ico('Phone', 40)}</span>` +
              `<div style="font-size:32px;letter-spacing:-.02em;font-variant-numeric:tabular-nums">${esc(s.emCall)}</div>` +
              `<div class="q" style="margin-top:8px;font-size:14px">${esc(s.emLbl)}</div>` +
              `<div class="q" data-emtimer="1" style="margin-top:16px;font-size:20px;font-variant-numeric:tabular-nums">${p2(el / 60)}:${p2(el % 60)}</div>` +
            `</div>`;
          return level(body, 100) + deck(btn('End call', { i: 'PhoneOff', at: 'data-a="em:end"', st: 'background:var(--bad);color:var(--base)' }));
        }
        const readout = s.emNum
          ? `<span style="font-size:28px;letter-spacing:.02em;font-variant-numeric:tabular-nums;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${esc(s.emNum)}</span>`
          : `<span style="font-size:20px;color:var(--ter)">112 · 119 · 110</span>`;
        const keys = KEYPAD.map(([d, sub]) => `<button data-a="em:d.${d}" aria-label="Dial ${d}">${d}<small>${sub}</small></button>`).join('');
        return `<div class="hd">Emergency<small>${esc(s.emNote || 'No SIM needed · Tap a contact or dial')}</small></div>` +
          `<div style="position:absolute;top:96px;left:12px;right:12px">${plain('User', 'Ibu (ICE)', '555 0101', 'Call', 'data-a="em:ice"')}</div>` +
          `<div style="position:absolute;top:172px;left:12px;right:12px;height:68px;display:flex;align-items:center;justify-content:space-between;gap:8px;padding-left:12px">` +
            `<div style="min-width:0;flex:1">${readout}</div>` +
            `<button data-a="em:del" aria-label="Delete digit" style="width:48px;height:48px;flex:none;display:grid;place-items:center;border-radius:var(--r-tombol);background:var(--card);color:var(--fg)">${ico('Backspace', 24)}</button>` +
          `</div>` +
          `<div class="keys" style="top:264px;bottom:98px;grid-template-columns:repeat(3,1fr)">${keys}</div>` +
          deck(btn('Clear', { i: 'Close', at: 'data-a="em:clr"' }) + btn('Call', { k: 'go', i: 'Phone', at: 'data-a="em:call"' }));
      },
      do_em(v) {
        const s = st(this);
        if (v.startsWith('d.')) { s.emNote = ''; if (s.emNum.length < 18) s.emNum += v.slice(2); this.draw(); }
        else if (v === 'del') { s.emNote = ''; s.emNum = s.emNum.slice(0, -1); this.draw(); }
        else if (v === 'clr') { s.emNote = ''; s.emNum = ''; this.draw(); }
        else if (v === 'ice') { s.emNote = ''; s.emCall = '555 0101'; s.emLbl = 'Ibu (ICE)'; s.emT0 = Date.now(); this.draw(); }
        else if (v === 'call') {
          if (!s.emNum) { s.emNote = 'Enter a number or tap ICE'; return this.draw(); }
          s.emNote = ''; s.emCall = s.emNum;
          s.emLbl = ['112', '119', '110'].includes(s.emNum) ? 'Emergency service' : 'Emergency dial';
          s.emT0 = Date.now(); this.draw();
        } else if (v === 'end') { s.emCall = ''; s.emLbl = ''; s.emNote = 'Call ended'; this.draw(); }
      },

      usbmode() {
        const s = st(this);
        const bg = `<div class="hd">USB connected<small>Windows PC · ${esc(s.usbStatus || 'Ready')}</small></div>` +
          stateView('Drive', 'USB connected', `Active mode: ${USB_MODES[s.usbMode]}`) +
          deck(btn('Choose USB mode', { k: 'go', i: 'Drive', at: 'data-a="usb:open"' }));
        if (!s.usbOp) return bg;
        const body = USB_MODES.map((label, i) => single(label, s.usbMode === i, `data-a="usb:m.${i}"`)).join('');
        return bg + sheet('Use USB for', 'Connected to Windows PC', body, btn('Done', { k: 'go', i: 'Check', at: 'data-a="usb:ok"' }), 'usb:close', 'Drive');
      },
      do_usb(v) {
        const s = st(this);
        if (v.startsWith('m.')) { s.usbMode = +v.slice(2); this.draw(); }
        else if (v === 'open') { s.usbOp = 1; this.draw(); this.rise(); }
        else if (v === 'close') { s.usbOp = 0; this.draw(); }
        else if (v === 'ok') { s.usbOp = 0; s.usbStatus = `Mode: ${USB_SHORT[s.usbMode]}`; this.draw(); }
      },

      screenrec() {
        const s = st(this);
        const sources = ['No audio', 'Device audio', 'Microphone'];
        const audioLbl = sources[s.srAudio] || sources[0];
        const sub = s.srRec ? 'Recording · 00:14 · 720p 30 fps' : (s.srStatus || 'Saves MP4 to Photos');
        if (s.srRec) {
          return `<div class="hd">Screen record<small>${esc(sub)}</small></div>` +
            `<div class="big" style="position:absolute;left:24px;top:112px;font-size:96px">00:14</div>` +
            `<div style="position:absolute;top:248px;left:12px;right:12px;display:flex;flex-direction:column;gap:8px">` +
              track('Recording active<small>12.4 MB</small>', 42, 56, { n: 34 }) +
              plain('Video', 'Resolution', '720×1280 · 30 fps', audioLbl) +
            `</div>` +
            deck(btn(s.srPaused ? 'Resume' : 'Pause', { i: s.srPaused ? 'Play' : 'Pause', at: 'data-a="srec:pause"' }) + btn('Stop', { k: 'go', i: 'Stop', at: 'data-a="srec:stop"' }));
        }
        return `<div class="hd">Screen record<small>${esc(sub)}</small></div>` +
          `<div style="position:absolute;top:96px;left:12px;right:12px;display:flex;flex-direction:column;gap:8px">` +
            cap('Audio source') +
            sources.map((label, i) => single(label, s.srAudio === i, `data-a="srec:aud.${i}"`)).join('') +
            cap('Options') +
            toggle('Show touches', 'Highlights taps on screen', s.srTouch, 'data-a="srec:tch"') +
          `</div>` +
          deck(btn('Start recording', { k: 'go', i: 'Video', at: 'data-a="srec:start"' }));
      },
      do_srec(v) {
        const s = st(this);
        if (v.startsWith('aud.')) { s.srAudio = +v.slice(4); this.draw(); }
        else if (v === 'tch') { s.srTouch = !s.srTouch; this.draw(); }
        else if (v === 'start') { s.srRec = true; s.srPaused = false; s.srStatus = ''; this.draw(); }
        else if (v === 'pause') { s.srPaused = !s.srPaused; this.draw(); }
        else if (v === 'stop') { s.srRec = false; s.srPaused = false; s.srStatus = 'Saved Screen_01.mp4 to Photos'; this.draw(); }
      },
    },
    {
      tick() {
        if (this.scr === 'emergency' && this._sysext && this._sysext.emCall) {
          const el = this.v.querySelector('[data-emtimer]');
          if (el) {
            const sec = Math.max(0, Math.floor((Date.now() - this._sysext.emT0) / 1000));
            el.textContent = `${p2(sec / 60)}:${p2(sec % 60)}`;
          }
        }
      },
      barColor() {
        if (this.scr === 'emergency' && this._sysext && this._sysext.emCall) return 'var(--on)';
        return '';
      },
    }
  );

  KADAR_EXT_SCREENS.push(
    { id: 'usbmode',   name: 'USB connection', icon: 'Drive', group: 'Shell Ekstensi', desc: 'Lembar mode USB saat kabel tersambung (Charging, MTP, RNDIS).' },
    { id: 'screenrec', name: 'Screen record',  icon: 'Video', group: 'Shell Ekstensi', desc: 'Rekam layar 720p 30fps dengan pilihan sumber audio.' }
  );
})();
