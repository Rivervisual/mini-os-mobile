/* App — Developer & Hardware (Hardware Status, Gyro Live, Speed Test, 3D Benchmark, Hardware-Gap States) */
(function () {
  const makeBars = phase => Array.from({ length: 24 }, (_, i) => {
    const wave = Math.sin((i + phase) * 0.65) * 14 + Math.cos((i * 1.7 + phase) * 0.4) * 10;
    return cl(Math.round(62 + wave), 28, 96);
  });

  const GAP_STATES = {
    modem: { tab: 'Modem', app: 'Messages', ico: 'PhoneOff', title: 'No cellular modem', sub: 'Messages works offline. Save a draft or connect to Wi-Fi to sync.', act: 'Save as draft', actIco: 'Edit', status: 'Draft saved locally' },
    cam:   { tab: 'Cam',   app: 'Camera',   ico: 'CameraOff', title: 'Camera unavailable', sub: 'The camera sensor driver is not ready on this device yet.', act: 'Open Hardware', actIco: 'Settings', status: 'Opened Hardware status' },
    mic:   { tab: 'Mic',   app: 'Recorder', ico: 'MicOff', title: 'No microphone found', sub: 'Audio capture hardware is offline. Existing clips stay playable.', act: 'View recordings', actIco: 'List', status: 'Showing saved recordings' },
    gyro:  { tab: 'Gyro',  app: 'Compass',  ico: 'Compass', title: 'Sensor unavailable', sub: 'Heading data needs the magnetometer and IMU stream to respond.', act: 'Try again', actIco: 'Refresh', status: 'Retrying IMU sensor stream' },
    net:   { tab: 'Net',   app: 'Weather',  ico: 'WifiOff', title: 'You are offline', sub: 'Live forecasts need Wi-Fi. Last update was 2 hours ago.', act: 'Use cached 28 deg', actIco: 'CloudUpload', status: 'Showing cached forecast (28 deg)' },
  };

  function st(p) {
    if (!p._dev) {
      p._dev = {
        page: 'hub', gx: 12, gy: -8, gz: 96, dl: 42.8, ul: 18.4, testing: false, status: '',
        bStage: 'idle', bStart: 0, bPct: 0, bFps: 59.4, bTemp: 42, bPhase: 0, bStatus: '', bBars: makeBars(0),
        gapTab: 'modem', gapStatus: '',
      };
    }
    return p._dev;
  }

  registerKadarExtension(
    { id: 'devhub', name: 'Developer & hardware', icon: 'Cpu', group: 'Mini OS Ekstensi', desc: 'Diagnostik hardware, Gyro Live, Speed Test, dan 3D Benchmark.' },
    {
      devhub() {
        const s = st(this);
        if (s.page === 'hw') {
          return `<div class="lay" data-d="sc">` +
              `<div class="sc" data-h="446" style="top:96px;left:12px;right:12px;padding-bottom:16px">` +
                cap('Hardware summary') +
                track('Ready<small>80%</small>', 80, 48, { n: 100 }) +
                track('Degraded<small>13%</small>', 13, 48, { n: 34 }) +
                track('Absent<small>7%</small>', 7, 48, { n: 14 }) +
                cap('Subsystems') +
                plain('Check', 'Display DSI', '720 × 1280 · 60 Hz', 'Ready') +
                plain('Check', 'Touchscreen', 'ft5435 · multitouch', 'Ready') +
                plain('Wifi', 'Wi-Fi 802.11n', 'wlan0 · connected', 'Ready') +
                plain('CameraOff', 'Camera sensor', 'Driver missing', 'Absent') +
                plain('PhoneOff', 'Cellular modem', 'RIL offline', 'Absent') +
              `</div>` +
            `</div>` +
            `<div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base);z-index:2">` +
              `<div class="hd">Hardware status<small>${esc(s.status || '15 subsystems checked')}</small></div>` +
            `</div>` +
            `<div class="foot" style="height:98px"></div>` +
            deck(btn('Test all', { k: 'go', i: 'Check', at: 'data-a="dev:testall"' }));
        }

        if (s.page === 'gyro') {
          return `<div class="hd">Gyro live<small>${esc(s.status || 'BMI160 IMU · 60 Hz')}</small></div>` +
            `<div style="position:absolute;left:12px;right:12px;top:112px">` +
              track(`Axis X<small>${s.gx} deg</small>`, cl(50 + s.gx / 2, 0, 100), 56, { n: 100 }) +
              track(`Axis Y<small>${s.gy} deg</small>`, cl(50 + s.gy / 2, 0, 100), 56, { n: 82 }) +
              track(`Axis Z<small>${s.gz} deg</small>`, cl(s.gz, 0, 100), 56, { n: 34 }) +
              plain('Compass', 'Sampling rate', 'BMI160 IMU', '60 Hz') +
            `</div>` +
            deck(btn('Zero', { i: 'Refresh', at: 'data-a="dev:gzero"' }) + btn('Sample', { k: 'go', i: 'Compass', at: 'data-a="dev:gsamp"' }));
        }

        if (s.page === 'speed') {
          return `<div class="hd">Speed test<small>${esc(s.status || 'Cloudflare edge')}</small></div>` +
            `<div style="position:absolute;left:24px;right:24px;top:108px;display:flex;align-items:baseline;gap:8px">` +
              `<span class="big" style="font-size:96px">${s.dl.toFixed(1)}</span>` +
              `<span class="q" style="font-size:16px">Mbps</span>` +
            `</div>` +
            `<div style="position:absolute;left:12px;right:12px;top:236px">` +
              track(`Download<small>${s.dl.toFixed(1)} Mbps</small>`, cl(s.dl, 0, 100), 56, { n: 100 }) +
              track(`Upload<small>${s.ul.toFixed(1)} Mbps</small>`, cl(s.ul * 2, 0, 100), 56, { n: 34 }) +
              plain('Globe', 'Ping and jitter', 'Cloudflare', '21 ms · 3 ms') +
            `</div>` +
            deck(btn(s.testing ? 'Testing…' : 'Run test', { k: 'go', i: 'Globe', dis: s.testing, at: 'data-a="dev:runspd"' }));
        }

        return `<div class="hd">Developer &amp; hardware<small>${esc(s.status || 'Diagnostics and sensors')}</small></div>` +
          `<div style="position:absolute;left:12px;right:12px;top:108px">` +
            plain('Cpu', 'Hardware status', '12 ready · 2 absent', '', 'data-a="dev:pg.hw"') +
            plain('Compass', 'Gyro live', 'IMU 6-axis stream', '', 'data-a="dev:pg.gyro"') +
            plain('Globe', 'Speed test', 'Cloudflare edge', '', 'data-a="dev:pg.speed"') +
            plain('Sliders', '3D Benchmark', 'Adreno 505 stress', '59.2 FPS', 'data-a="open:bench3d"') +
            plain('Info', 'Hardware-gap states', 'Degraded state previews', '', 'data-a="open:degraded"') +
          `</div>`;
      },

      bench3d() {
        const s = st(this);
        if (s.bStage === 'running') {
          const comb = `<div style="position:absolute;left:12px;right:12px;top:236px;height:120px;display:flex;align-items:flex-end;gap:4px;padding:12px;background:var(--card);border-radius:var(--r-petak)">` +
            s.bBars.map((h, i) => `<i style="flex:1;height:${h}%;background:${i >= 20 ? 'var(--acc)' : mix(34)};border-radius:2px"></i>`).join('') +
          `</div>`;
          return `<div class="hd">3D Benchmark<small>Running · ${s.bTemp} °C</small></div>` +
            `<div style="position:absolute;left:24px;right:24px;top:108px;display:flex;align-items:baseline;gap:8px">` +
              `<span class="big" style="font-size:96px">${s.bFps.toFixed(1)}</span>` +
              `<span class="q" style="font-size:16px">FPS</span>` +
            `</div>` +
            comb +
            `<div style="position:absolute;left:12px;right:12px;top:384px">` +
              track(`GPU stress<small>${s.bPct}%</small>`, s.bPct, 56) +
            `</div>` +
            deck(btn('Cancel', { i: 'Close', at: 'data-a="dev:bcancel"' }));
        }

        if (s.bStage === 'done') {
          return `<div class="hd">3D Benchmark<small>Completed · Adreno 505</small></div>` +
            `<div style="position:absolute;left:24px;right:24px;top:108px;display:flex;align-items:baseline;gap:8px">` +
              `<span class="big" style="font-size:96px">59.4</span>` +
              `<span class="q" style="font-size:16px">FPS</span>` +
            `</div>` +
            `<div style="position:absolute;left:12px;right:12px;top:236px">` +
              plain('Sliders', '1% low', 'Minimum frame stability', '56.1 FPS') +
              plain('Clock', 'Avg frametime', 'Target 16.6 ms', '16.8 ms') +
              plain('Cpu', 'Peak temperature', 'Thermal margin OK', '44 °C') +
            `</div>` +
            deck(btn('Run again', { k: 'go', i: 'Refresh', at: 'data-a="dev:bstart"' }));
        }

        return `<div class="hd">3D Benchmark<small>${esc(s.bStatus || 'Adreno 505 · Target 60 FPS')}</small></div>` +
          `<div style="position:absolute;left:12px;right:12px;top:112px">` +
            plain('Cpu', 'Renderer', 'Qualcomm Adreno 505', 'GLES 3.2') +
            plain('Clock', 'Duration', 'Live GPU stress', '5 s') +
            plain('Sliders', 'Last run', '0 jank frames', '59.2 FPS') +
          `</div>` +
          deck(btn('Start benchmark', { k: 'go', i: 'Play', at: 'data-a="dev:bstart"' }));
      },

      degraded() {
        const s = st(this);
        const key = s.gapTab;
        const g = GAP_STATES[key] || GAP_STATES.modem;
        const tabs = `<div class="deck" style="bottom:92px">` +
          Object.entries(GAP_STATES).map(([k, item]) =>
            btn('', { k: key === k ? 'on' : '', i: item.ico, at: `data-a="dev:gtab.${k}" aria-label="${item.tab}"`, st: 'min-width:44px' })
          ).join('') +
        `</div>`;
        return `<div class="hd">${g.app}<small>${esc(s.gapStatus || 'Hardware unavailable')}</small></div>` +
          stateView(g.ico, g.title, g.sub) +
          tabs +
          deck(btn(g.act, { k: 'go', i: g.actIco, at: 'data-a="dev:gact"' }));
      },

      do_dev(v) {
        const s = st(this);
        if (v.startsWith('pg.')) { s.page = v.slice(3); s.status = ''; this.sy = 0; this.draw(); }
        else if (v === 'testall') { s.status = '12 ready, 2 absent'; this.draw(); }
        else if (v === 'gzero') { s.gx = 0; s.gy = 0; s.gz = 0; s.status = 'Gyro zeroed'; this.draw(); }
        else if (v === 'gsamp') {
          s.gx = Math.round(((s.gx + 27) % 100) - 50);
          s.gy = Math.round(((s.gy + 19) % 80) - 40);
          s.gz = Math.round((s.gz + 23) % 100);
          s.status = '';
          this.draw();
        } else if (v === 'runspd' && !s.testing) {
          s.testing = true; s.status = 'Testing…'; this.draw();
          setTimeout(() => {
            s.testing = false;
            s.dl = s.dl > 50 ? 42.8 : 54.2;
            s.ul = s.ul > 20 ? 18.4 : 23.6;
            s.status = 'Speed test complete';
            if (this.scr === 'devhub') this.draw();
          }, 900);
        } else if (v === 'bstart') {
          s.bStage = 'running'; s.bStart = 0; s.bPct = 0; s.bTemp = 42; s.bPhase = 0; s.bStatus = ''; s.bBars = makeBars(0);
          this.draw();
        } else if (v === 'bcancel') {
          s.bStage = 'idle'; s.bPct = 0; s.bStatus = 'Benchmark cancelled'; this.draw();
        } else if (v.startsWith('gtab.')) {
          const k = v.slice(5);
          if (GAP_STATES[k]) { s.gapTab = k; s.gapStatus = ''; this.draw(); }
        } else if (v === 'gact') {
          const g = GAP_STATES[s.gapTab] || GAP_STATES.modem;
          s.gapStatus = g.status;
          this.draw();
        }
      },
    },
    {
      back() {
        if (this.scr === 'devhub' && this._dev && this._dev.page !== 'hub') {
          this._dev.page = 'hub';
          this._dev.status = '';
          this.sy = 0;
          this.draw();
          return true;
        }
        return false;
      },
      tick(t) {
        if (this.scr !== 'bench3d' || !this._dev || this._dev.bStage !== 'running') return;
        const s = this._dev;
        if (!s.bStart) s.bStart = t;
        const elapsed = Math.max(0, t - s.bStart);
        const nextPct = cl(Math.round(elapsed / 50), 0, 100);
        if (nextPct === s.bPct && elapsed < 5000) return;
        s.bPct = nextPct;
        s.bPhase += 1;
        s.bFps = +(58.2 + (Math.sin(s.bPhase * 0.45) + 1) * 0.9).toFixed(1);
        s.bTemp = s.bPct > 65 ? 44 : s.bPct > 30 ? 43 : 42;
        s.bBars = makeBars(s.bPhase * 0.7);
        if (elapsed >= 5000) { s.bStage = 'done'; s.bPct = 100; s.bFps = 59.4; }
        this.draw();
      },
    }
  );

  KADAR_EXT_SCREENS.push(
    { id: 'bench3d', name: '3D Benchmark', icon: 'Sliders', group: 'Mini OS Ekstensi', desc: 'Uji beban GPU Adreno 505: FPS besar, sisir frametime, dan lintasan kemajuan.' },
    { id: 'degraded', name: 'Hardware-gap states', icon: 'Info', group: 'Mini OS Ekstensi', desc: 'Fallback jujur stateView saat modem, kamera, mikrofon, sensor, atau jaringan absen.' }
  );
})();
