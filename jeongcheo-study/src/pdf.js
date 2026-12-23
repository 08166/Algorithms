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

// 흰 바탕을 투명하게 바꿔 카드의 색이 비치게 한다. 흰 종이에 올리면 원래 색과 똑같다
function clearWhite(context, width, height) {
  const image = context.getImageData(0, 0, width, height);
  const data = image.data;
  for (let i = 0; i < data.length; i += 4) {
    const white = Math.min(data[i], data[i + 1], data[i + 2]);
    const alpha = 255 - white;
    for (let c = i; c < i + 3; c++) data[c] = alpha ? ((data[c] - white) * 255) / alpha : 0;
    data[i + 3] = alpha;
  }
  context.putImageData(image, 0, 0);
}

/// host 안의 canvas마다 data-box("쪽,왼쪽,위,너비,높이")에 적힌 부분을 그린다.
/// lazy 이면 host를 밀어 가까워진 canvas만 그리고, 멀어지면 메모리를 비운다.
/// lazy 가 아니면 카드 안에 놓는 조각이라 흰 바탕을 지운다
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
      const context = canvas.getContext("2d");
      context.drawImage(page, left, top, wide, high, 0, 0, wide, high);
      if (!lazy) clearWhite(context, wide, high);
      done(true);
    } catch {
      state.width = 0;
      if (!stopped) done(false);
    }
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
  return () => {
    stopped = true;
    near.disconnect();
    size.disconnect();
  };
}
