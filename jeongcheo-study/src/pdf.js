// PDF 원본에서 필요한 부분을 화면에 그린다. 파일은 고치지 않는다
const base = new URL("pdfjs/", document.baseURI);
const MAX_SCALE = 4;
const KEPT_PAGES = 2;
let library;
const files = new Map();
// 그려 둔 쪽. 한 쪽에 문제가 여러 개라 다음 문제에서 다시 쓴다
const pages = new Map();

function open(url) {
  library ??= import(new URL("pdf.min.mjs", base).href).then((lib) => {
    lib.GlobalWorkerOptions.workerSrc = new URL("pdf.worker.min.mjs", base).href;
    return lib;
  });
  if (!files.has(url)) {
    const file = library.then((lib) => lib.getDocument({ url: new URL(url, document.baseURI).href }).promise);
    files.set(url, file);
    // 실패한 결과를 남기지 않아 다시 열 수 있게 한다
    file.catch(() => { files.delete(url); library = undefined; });
  }
  return files.get(url);
}

async function render(url, number, scale) {
  const page = await (await open(url)).getPage(number);
  const viewport = page.getViewport({ scale });
  const canvas = document.createElement("canvas");
  canvas.width = Math.ceil(viewport.width);
  canvas.height = Math.ceil(viewport.height);
  await page.render({ canvas, viewport }).promise;
  return canvas;
}

function pageAt(url, number, scale) {
  const key = `${url} ${number} ${scale}`;
  const page = pages.get(key) ?? render(url, number, scale);
  // 방금 쓴 쪽을 맨 뒤로 보내고 오래된 쪽부터 버린다
  pages.delete(key);
  pages.set(key, page);
  page.catch(() => pages.delete(key));
  for (const old of [...pages.keys()].slice(0, -KEPT_PAGES)) pages.delete(old);
  return page;
}

/// 흰 종이와 검은 글자를 카드의 색에 맞춘다. 바탕이 어두우면 글자를 밝게 뒤집는다.
/// 바탕까지 그림에 칠해 두어, 브라우저가 카드의 색을 바꿔도 글자가 묻히지 않는다
function paint(canvas) {
  const context = canvas.getContext("2d");
  const { width, height } = canvas;
  const image = context.getImageData(0, 0, width, height);
  // 색 이름을 숫자로 바꾸려고 한 점을 칠해 읽는다
  context.fillStyle = getComputedStyle(canvas).backgroundColor;
  context.fillRect(0, 0, 1, 1);
  const paper = context.getImageData(0, 0, 1, 1).data;
  const ink = paper[0] + paper[1] + paper[2] < 384 ? 255 : 0;
  const { data } = image;
  for (let i = 0; i < data.length; i += 4) {
    for (let c = 0; c < 3; c++) data[i + c] = ink + ((paper[c] - ink) * data[i + c]) / 255;
  }
  context.putImageData(image, 0, 0);
}

const MARKS = "①②③④";

// 쪽마다 읽어 둔 글자. 다음 문제를 바로 보여 준다
const readings = new Map();

function read(url, number) {
  const key = `${url} ${number}`;
  if (!readings.has(key)) {
    const reading = open(url).then((file) => file.getPage(number))
      .then(async (page) => ({ height: page.view[3], items: (await page.getTextContent()).items }));
    readings.set(key, reading);
    reading.catch(() => readings.delete(key));
  }
  return readings.get(key);
}

/// 영역 안의 글자를 줄마다 읽는다
async function lines(url, box) {
  const [number, x, y, w, h] = box.split(",").map(Number);
  const { height, items } = await read(url, number);
  const found = [];
  for (const { str, transform, width } of items) {
    const left = transform[4];
    const base = height - transform[5];
    if (!str || base <= y + 3 || base > y + h + 1 || left >= x + w - 1 || left + width <= x + 1) continue;
    const line = found.find((l) => Math.abs(l.base - base) < 3) ?? found[found.push({ base, parts: [] }) - 1];
    line.parts.push({ left, str });
  }
  return found.sort((a, b) => a.base - b.base)
    .map((l) => l.parts.sort((a, b) => a.left - b.left).map((p) => p.str).join("").trim())
    .filter(Boolean);
}

/// data-text("영역;영역")에 적힌 곳의 글자를 읽는다. 문장은 고치지 않고 줄바꿈만 잇는다.
/// 앞의 문제 번호와 보기 번호는 화면에 따로 있으므로 뺀다
async function sentence(target, url) {
  const { text, breaks, mark } = target.dataset;
  const all = (await Promise.all(text.split(";").map((box) => lines(url, box)))).flat();
  let whole = all.map((line, i) => (i && breaks[i - 1] !== "+" ? " " : "") + line).join("");
  // 짧은 보기는 한 줄에 두 개가 붙어 있다
  if (mark) whole = whole.split(new RegExp(`(?=[${MARKS}])`)).find((part) => part[0] === MARKS[mark - 1]) ?? "";
  whole = whole.replace(mark ? /^.\s*/ : /^\d+\.\s*/, "").trim();
  if (!whole) throw new Error(`글자가 없음: ${text}`);
  return whole;
}

/// 문제를 열기 전에 파일과 첫 쪽을 미리 읽는다
export function warm(url) {
  read(url, 1).catch(() => {});
}

/// host 안의 글자 자리를 채우고, canvas마다 data-box("쪽,왼쪽,위,너비,높이")에 적힌 부분을 그린다.
/// lazy 이면 host를 밀어 가까워진 canvas만 그리고, 멀어지면 메모리를 비운다.
/// lazy 가 아니면 카드 안에 놓는 조각이라 카드의 색에 맞춘다
export function show(host, url, lazy, done) {
  const states = new Map();
  let stopped = false;

  async function draw(canvas) {
    const state = states.get(canvas);
    const width = canvas.getBoundingClientRect().width;
    if (stopped || !state.near || !width || width === state.width) return;
    state.width = width;
    const [number, x, y, w, h] = canvas.dataset.box.split(",").map(Number);
    const wanted = Math.min((width / w) * (devicePixelRatio || 1), MAX_SCALE);
    const scale = Math.round(wanted * 100) / 100;
    try {
      const page = await pageAt(url, number, scale);
      if (stopped || state.width !== width) return;
      const [left, top, wide, high] = [x, y, w, h].map((n) => Math.round(n * scale));
      canvas.width = wide;
      canvas.height = high;
      canvas.getContext("2d").drawImage(page, left, top, wide, high, 0, 0, wide, high);
      if (lazy) done(true);
      else paint(canvas);
    } catch {
      state.width = 0;
      if (!stopped) done(false);
    }
  }

  const texts = [...host.querySelectorAll("[data-text]")];
  if (texts.length) {
    // 자리를 다시 쓰므로 앞 문제의 글자부터 지우고, 다 읽은 다음 한꺼번에 채운다
    for (const t of texts) t.textContent = "";
    Promise.all(texts.map((t) => sentence(t, url))).then((all) => {
      if (stopped) return;
      texts.forEach((t, i) => { t.textContent = all[i]; });
      done(true);
    }, () => stopped || done(false));
  }

  const near = new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) {
      const state = states.get(target);
      state.near = isIntersecting;
      if (isIntersecting) { draw(target); continue; }
      state.width = 0;
      target.width = target.height = 0;
    }
  }, { root: host, rootMargin: "100% 0px" });
  const size = new ResizeObserver((entries) => entries.forEach((e) => draw(e.target)));

  for (const canvas of host.querySelectorAll("canvas")) {
    states.set(canvas, { near: !lazy, width: 0 });
    if (lazy) near.observe(canvas);
    size.observe(canvas);
  }
  // 밝기를 바꾸면 카드의 색으로 다시 그린다
  const theme = new MutationObserver(() => {
    if (lazy) return;
    for (const [canvas, state] of states) { state.width = 0; draw(canvas); }
  });
  theme.observe(document.documentElement, { attributeFilter: ["data-theme"] });
  return () => {
    stopped = true;
    theme.disconnect();
    near.disconnect();
    size.disconnect();
  };
}
