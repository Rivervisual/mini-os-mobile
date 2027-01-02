/* KADAR Simulator Extension Registry
 * Menghubungkan app ekstensi Mini OS & sub-halaman AOSP ke class Phone ASLI
 * tanpa memodifikasi perilaku Source of Truth di kadar.html / panduan.html.
 */
const KADAR_EXT_HOOKS = { fld: [], enter: [], back: [], tick: [], barColor: [] };
const KADAR_EXT_SCREENS = [];

function registerKadarExtension(meta, proto, hooks = {}) {
  if (meta) KADAR_EXT_SCREENS.push(meta);
  if (proto) Object.assign(Phone.prototype, proto);
  if (hooks.fld) KADAR_EXT_HOOKS.fld.push(hooks.fld);
  if (hooks.enter) KADAR_EXT_HOOKS.enter.push(hooks.enter);
  if (hooks.back) KADAR_EXT_HOOKS.back.push(hooks.back);
  if (hooks.tick) KADAR_EXT_HOOKS.tick.push(hooks.tick);
  if (hooks.barColor) KADAR_EXT_HOOKS.barColor.push(hooks.barColor);
}

Object.assign(Phone.prototype, {
  _extFld() {
    for (const fn of KADAR_EXT_HOOKS.fld) {
      const r = fn.call(this);
      if (r) return r;
    }
    return null;
  },
  _extEnter() {
    for (const fn of KADAR_EXT_HOOKS.enter) {
      if (fn.call(this)) return true;
    }
    return false;
  },
  _extBack() {
    for (const fn of KADAR_EXT_HOOKS.back) {
      if (fn.call(this)) return true;
    }
    return false;
  },
  _extTick(t) {
    for (const fn of KADAR_EXT_HOOKS.tick) fn.call(this, t);
  },
  _extBarColor() {
    for (const fn of KADAR_EXT_HOOKS.barColor) {
      const c = fn.call(this);
      if (c) return c;
    }
    return '';
  },
});
