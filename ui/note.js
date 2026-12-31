const { invoke } = window.__TAURI__.core;
const title = document.getElementById('title');
const text = document.getElementById('text');
const pin = document.getElementById('pin');
const unsaved = document.getElementById('unsaved');

// Rust calls this after each save.
window.washi = { saveFailed: failed => { unsaved.hidden = !failed; } };

function showPin(pinned) {
  const label = pinned ? 'Unpin' : 'Pin on top';
  pin.setAttribute('aria-pressed', pinned);
  pin.setAttribute('aria-label', label);
  pin.title = label;
}

function write() {
  invoke('write_note', { title: title.value, text: text.value })
    .catch(() => window.washi.saveFailed(true));
}

title.addEventListener('input', write);
text.addEventListener('input', write);
title.addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.isComposing) {
    e.preventDefault();
    text.focus();
  }
});

pin.addEventListener('click', async () => {
  const pinned = pin.getAttribute('aria-pressed') !== 'true';
  await invoke('pin_note', { pinned });
  showPin(pinned);
});

// Anything that isn't for typing or pressing moves the whole window.
document.addEventListener('mousedown', e => {
  if (e.button !== 0 || e.target.closest('input, textarea, button')) return;
  e.preventDefault();
  document.activeElement?.blur();
  invoke('drag_note');
});

// This is a note, not a web page.
document.addEventListener('contextmenu', e => {
  if (!e.target.closest('input, textarea')) e.preventDefault();
});
document.addEventListener('keydown', e => {
  const key = e.key.toLowerCase();
  if (key === 'f5' || (e.ctrlKey && ['r', 'p', 'f', 'g', 'j', 'u', '+', '-', '='].includes(key))) e.preventDefault();
});
document.addEventListener('wheel', e => { if (e.ctrlKey) e.preventDefault(); }, { passive: false });
for (const type of ['dragover', 'drop']) {
  document.addEventListener(type, e => {
    if (!e.target.closest('input, textarea') || e.dataTransfer?.types.includes('Files')) e.preventDefault();
  });
}

(async () => {
  try {
    const note = await invoke('read_note');
    title.value = note.title;
    text.value = note.text;
    showPin(note.pinned);
    await document.fonts.load('21px Gaegu');
  } finally {
    // A hidden window may not paint, so don't wait on a frame here.
    await invoke('show_note');
  }
})();
