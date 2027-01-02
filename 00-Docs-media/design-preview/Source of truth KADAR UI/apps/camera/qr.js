/* App Extension — Camera QR Scanner Mode (AOSP 13+ on KADAR Phone Engine) */
(function () {
  function st(p) {
    if (!p._qr) p._qr = { mode: 'qr', torch: false, found: null, status: '' };
    return p._qr;
  }

  const cornerBrackets = () => {
    const mk = pos => `<i style="position:absolute;width:28px;height:28px;${pos}"></i>`;
    return `<div style="position:absolute;left:76px;right:76px;top:164px;height:208px;pointer-events:none">` +
      mk('left:0;top:0;border-left:3px solid var(--acc);border-top:3px solid var(--acc);border-top-left-radius:8px') +
      mk('right:0;top:0;border-right:3px solid var(--acc);border-top:3px solid var(--acc);border-top-right-radius:8px') +
      mk('left:0;bottom:0;border-left:3px solid var(--acc);border-bottom:3px solid var(--acc);border-bottom-left-radius:8px') +
      mk('right:0;bottom:0;border-right:3px solid var(--acc);border-bottom:3px solid var(--acc);border-bottom-right-radius:8px') +
      `<div style="position:absolute;left:16px;right:16px;top:50%;height:2px;background:var(--acc);opacity:.7"></div>` +
    `</div>`;
  };

  registerKadarExtension(
    { id: 'camera_qr', name: 'Camera QR scanner', icon: 'Scan', group: 'Mini OS Ekstensi', desc: 'Mode QR di Camera untuk memindai tautan URL atau jaringan Wi-Fi.' },
    {
      camera_qr() {
        const s = st(this);
        const title = s.mode === 'qr' ? 'QR scanner' : s.mode === 'video' ? 'Video' : 'Photo';
        const sub = s.mode === 'qr' ? 'Point at a code' : s.torch ? 'Flash on' : 'Ready';
        const viewfinder = `<div style="position:absolute;inset:0;background:linear-gradient(180deg,${mix(18)} 0%,var(--base) 68%)"></div>`;
        const frame = s.mode === 'qr' ? cornerBrackets() : '';

        const modeDeck = `<div class="deck" style="bottom:92px">` +
          btn('', { k: s.mode === 'photo' ? 'on' : '', i: 'Camera', at: 'data-a="qr:mode.photo" aria-label="Photo"' }) +
          btn('', { k: s.mode === 'video' ? 'on' : '', i: 'Video', at: 'data-a="qr:mode.video" aria-label="Video"' }) +
          btn('', { k: s.mode === 'qr' ? 'on' : '', i: 'Scan', at: 'data-a="qr:mode.qr" aria-label="QR"' }) +
        `</div>`;

        const mainDeck = deck(
          btn('Scan QR', { k: 'go', i: 'Scan', at: 'data-a="qr:scan"' }) +
          btn('', { k: s.torch ? 'on' : '', i: 'Flashlight', f1: 0, at: 'data-a="qr:torch" aria-label="Toggle torch"' })
        );

        let pop = '';
        if (s.found === 'link') {
          pop = sheet(
            'Link found',
            'https://kadar-os.local/docs',
            plain('Globe', 'Open in Browser', 'Opens via DockDroid', '', 'data-a="qr:open"') +
              plain('Copy', 'Copy link', 'Saves to Clipboard', '', 'data-a="qr:copy"') +
              plain('Wifi', 'Switch to Wi-Fi QR demo', 'SSID: Rumah 5G', '', 'data-a="qr:wifi"'),
            btn('Cancel', { i: 'Close', at: 'data-a="qr:no"' }),
            'qr:no',
            'Scan'
          );
        } else if (s.found === 'wifi') {
          pop = sheet(
            'Wi-Fi network found',
            'SSID: Rumah 5G · WPA2',
            plain('Wifi', 'Connect to Rumah 5G', 'Save and join automatically', '', 'data-a="qr:join"') +
              plain('Copy', 'Copy password', 'Saves to Clipboard', '', 'data-a="qr:copy"') +
              plain('Scan', 'Back to link demo', 'https://kadar-os.local/docs', '', 'data-a="qr:link"'),
            btn('Cancel', { i: 'Close', at: 'data-a="qr:no"' }),
            'qr:no',
            'Wifi'
          );
        }

        return viewfinder +
          `<div class="hd">${title}<small>${esc(s.status || sub)}</small></div>` +
          frame + modeDeck + mainDeck + pop;
      },
      do_qr(v) {
        const s = st(this);
        if (v.startsWith('mode.')) { s.mode = v.slice(5); s.status = ''; this.draw(); }
        else if (v === 'torch') { s.torch = !s.torch; s.status = ''; this.draw(); }
        else if (v === 'scan') { s.mode = 'qr'; s.found = 'link'; s.status = ''; this.draw(); this.rise(); }
        else if (v === 'no') { s.found = null; this.draw(); }
        else if (v === 'wifi' || v === 'link') { s.found = v; this.draw(); }
        else if (v === 'open') { s.found = null; this.act('open:browser'); }
        else if (v === 'copy') { s.found = null; this.clips.unshift(['https://kadar-os.local/docs', 0, 0]); s.status = 'Copied to Clipboard'; this.draw(); }
        else if (v === 'join') { s.found = null; this.net = 'Rumah 5G'; this.sig = 71; s.status = 'Connected to Rumah 5G'; this.draw(); }
      },
    }
  );
})();
