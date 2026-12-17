// Rows follow the direction tags in penjinak.aseprite, starting at south.
const rows = [[3, 4, 5], [2, 0, 6], [1, 0, 7]];
const frameMs = 90;
let sheet;

export function createPenjinak() {
  if (!sheet && typeof Image !== 'undefined') {
    sheet = new Image();
    sheet.src = new URL('./sprites/regent.png', import.meta.url).href;
  }
  return { row: 0, started: 0, until: -Infinity };
}

export function stepPenjinak(actor, dx, dy, moved, now = performance.now()) {
  if (!dx && !dy) return;
  actor.row = rows[Math.sign(dy) + 1][Math.sign(dx) + 1];
  if (moved && now >= actor.until) actor.started = now;
  actor.until = moved ? now + frameMs * 4 : -Infinity;
}

// Aura api ungu di belakang Sang Regent. Tanpa gerak bila pengguna meminta mengurangi animasi.
const calm = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)');
function drawAura(ctx, footX, footY, now) {
  const t = calm?.matches ? 0 : now / 110;
  ctx.fillStyle = '#7a3cff26'; ctx.fillRect(footX - 13, footY - 30, 26, 29);
  ctx.fillStyle = '#9a5cff30'; ctx.fillRect(footX - 9, footY - 26, 18, 24);
  for (let i = 0; i < 9; i++) {
    const rise = (t + i * 1.3) % 6;
    const x = Math.round(footX - 12 + (i * 53) % 24 + Math.sin(t * .7 + i) * 1.5);
    const y = Math.round(footY - 3 - rise * 5);
    const size = rise < 4 ? 2 : 1;
    ctx.fillStyle = rise < 2 ? '#e2c4ff' : rise < 4 ? '#a56bff' : '#6a34d0aa';
    ctx.fillRect(x, y, size, size + (rise < 3 ? 1 : 0));
  }
}

export function drawPenjinak(ctx, actor, footX, footY, now = performance.now()) {
  ctx.fillStyle = '#1a0f2a66';
  ctx.fillRect(footX - 7, footY - 2, 14, 3);
  drawAura(ctx, footX, footY, now);
  if (!sheet?.complete || !sheet.naturalWidth) return;
  const elapsed = Math.max(0, now - actor.started);
  const frame = now < actor.until ? (1 + Math.floor(elapsed / frameMs)) % 4 : 0;
  ctx.drawImage(sheet, frame * 32, actor.row * 36, 32, 36, footX - 16, footY - 33, 32, 36);
}
