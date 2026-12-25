// 線を描いて、画面の送りと指の位置を受け取る。640 本の線がどこにあるかは、全部 Rust（draw）が決める
// make が空白を落とせるように、文は必ず ; で終える。正規表現と、` の中の ` は使わない
{
const id = name => document.getElementById(name), all = query => [...document.querySelectorAll(query)];
const canvas = id('c'), told = id('told'), times = all('.race em'), calm = matchMedia('(prefers-reduced-motion:reduce)');
const clamp = x => Math.min(1, Math.max(0, x));
// 線を乗せる四角。番号は draw と同じ
const spots = all('[data-spot]');
// 場面の始まり。上の端が、画面の高さの 0.9 倍（か 0.8 倍）から 0.3 倍まで来る間に、次の場面へ移る
const scenes = all('.s').map(e => [e, e.previousElementSibling.matches('.step') ? .9 : .8]);
// 後ろを線が通るときに、線を薄くする文。1 コマに 8 つまで
const words = all('h1,.say,#told,.txt>div,.won h2,.won li>.v,.won li>div:not(.b),.note,.get h2,.get p'), quiet = new Float32Array(32);
let rust, gl, boxes, size, hush, last = 0, racing = 0;

// 1 本の線は、傾いた四角 1 つ。画素ごとに、四角が覆う割合だけ色を足す。足し算なので、隣とぴったり並んでもつなぎ目が出ない
const SHADERS = ['{{line.vert}}', '{{line.frag}}'];
const paint = () => {
  gl = canvas.getContext('webgl2', {antialias: false, alpha: false, powerPreference: 'high-performance'});
  const program = gl.createProgram();
  for (const i of [0, 1]) {
    const shader = gl.createShader(i ? gl.FRAGMENT_SHADER : gl.VERTEX_SHADER);
    gl.shaderSource(shader, '#version 300 es\nprecision highp float;' + SHADERS[i]);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  gl.useProgram(program);
  size = gl.getUniformLocation(program, 'size');
  hush = gl.getUniformLocation(program, 'hush');
  // draw が返す 8 つの数を、4 つ（真ん中、幅、高さ）と 3 つ（傾き、濃さ、赤み）に分けて渡す。最後の 1 つは draw だけが使う
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, 20480, gl.DYNAMIC_DRAW);
  for (const [i, count, from] of [[0, 4, 0], [1, 3, 16]]) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i, count, gl.FLOAT, false, 32, from);
    gl.vertexAttribDivisor(i, 1);
  }
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE);
  gl.clearColor(.0667, .0745, .0902, 1);
  fit();
};
const fit = () => {
  const dense = Math.min(3, devicePixelRatio || 1), wide = canvas.clientWidth, high = canvas.clientHeight;
  canvas.width = Math.round(wide * dense);
  canvas.height = Math.round(high * dense);
  gl.viewport(0, 0, canvas.width, canvas.height);
  gl.uniform3f(size, wide, high, dense);
};

const loop = now => {
  requestAnimationFrame(loop);
  const seconds = Math.min(.05, (now - last) / 1e3), high = innerHeight;
  last = now;
  for (const e of spots) {
    const r = e.getBoundingClientRect();
    boxes.set([r.left, r.top, r.width, r.height], e.dataset.spot * 4);
  }
  let scene = 1, n = 0;
  for (const [e, from] of scenes) scene += clamp((from - e.getBoundingClientRect().top / high) / (from - .3));
  quiet.fill(-999);
  for (const e of words) {
    const r = e.getBoundingClientRect();
    let seen = 1;
    // 固定した図の下へ入っていく文は、図に重なる前に消す
    if (e.parentNode.className == 'txt') {
      seen = r.left > boxes[8] + boxes[10] ? 1 : clamp((r.top - boxes[9] - boxes[11] + 30) / 60);
      if (e.seen != seen) e.style.opacity = e.seen = seen;
    }
    if (seen > .5 && r.bottom > 0 && r.top < high && n < 32) {
      quiet.set([r.left, r.top, r.right, r.bottom], n);
      n += 4;
    }
  }
  gl.uniform4fv(hush, quiet);
  const lines = rust.frame(seconds, scene, calm.matches ? 1 : 0);
  if (gl.isContextLost()) return;
  gl.bufferSubData(gl.ARRAY_BUFFER, 0, new Float32Array(rust.memory.buffer, lines, 5120));
  gl.clear(gl.COLOR_BUFFER_BIT);
  gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, 640);
  if (racing) tell();
};

// 走っている間に変わる数字と、失格の out
const svg = (wide, letters) => '<svg class="v" viewBox="0 -146 ' + wide + ' 150">' + letters.map(([c, x]) => '<use href="#.' + c + '" x="' + x + '"/>').join('') + '</svg>';
const tell = () => {
  times.forEach((e, lane) => {
    const text = String(Math.max(1, Math.round(rust.ms(lane))));
    if (e.text != text) e.innerHTML = svg(text.length * 108 - 14, [...text].map((c, i) => [c, i * 108])) + ' ms';
    e.text = text;
  });
  if (!rust.done()) return;
  racing = 0;
  times[4].innerHTML = svg(266, [['o', 0], ['u', 120], ['t', 212]]);
  times[4].className = 'out';
  told.textContent = `v3 was ${Math.round(rust.ms(0) / rust.ms(3))} times as fast as the reference, with the same ${rust.total(0).toLocaleString('en')} primes. The broken one was just as fast, but it missed ${rust.total(0) - rust.total(4)}, so it is out.`;
};
const race = () => {
  if (racing) return;
  racing = 1;
  times.forEach(e => e.text = e.className = '');
  id('race').classList.remove('off');
  told.innerHTML = `All five count the primes below <b>${rust.ready().toLocaleString('en')}</b>. The width of a stroke is an answer, and the reference checks every stroke it passes.`;
};
id('again').onclick = race;

const copy = id('copy'), code = copy.previousElementSibling;
copy.onclick = async () => {
  try {
    await navigator.clipboard.writeText(code.textContent);
    copy.textContent = 'Copied';
  } catch {
    getSelection().selectAllChildren(code);
  }
  setTimeout(() => copy.textContent = 'Copy', 1600);
};

// 動く絵を出せない環境（古いブラウザー、WebGL や WebAssembly が使えない）では、止まった縞に替える。文とコマンドは、どちらでも読める
(async () => {
  const packed = Uint8Array.from(atob('{{wasm}}'), c => c.charCodeAt());
  const bytes = await new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream('deflate-raw'))).arrayBuffer();
  rust = (await WebAssembly.instantiate(bytes, {io: {now: () => performance.now()}})).instance.exports;
  boxes = new Float32Array(rust.memory.buffer, rust.spots(), 32);
  paint();
  new ResizeObserver(fit).observe(canvas);
  canvas.addEventListener('webglcontextlost', e => e.preventDefault());
  canvas.addEventListener('webglcontextrestored', paint);
  const feel = e => {
    const p = e.touches?.[0] || e;
    rust.touch(p.clientX, p.clientY, 1);
  };
  const leave = () => rust.touch(0, 0, 0);
  for (const kind of ['pointermove', 'touchstart', 'touchmove']) addEventListener(kind, feel, {passive: true});
  for (const kind of ['touchend', 'touchcancel']) addEventListener(kind, leave);
  document.documentElement.onpointerleave = leave;
  requestAnimationFrame(now => {
    last = now;
    loop(now);
  });
  setTimeout(race, calm.matches ? 0 : 1400);
})().catch(e => {
  document.body.className = 'plain';
  throw e;
});
}
