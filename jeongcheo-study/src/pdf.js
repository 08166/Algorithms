// PDF 원본을 화면에 그린다. 파일은 고치지 않고 보이는 범위와 크기만 정한다
const base = new URL("pdfjs/", document.baseURI);
const MAX_RATIO = 2;
let library;
const files = new Map();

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

/// host 안의 canvas를 화면에 가까워질 때 그리고, 멀어지면 메모리를 비운다
export function show(host, url, done) {
  const states = new Map();
  let stopped = false;

  async function draw(canvas) {
    const state = states.get(canvas);
    const width = canvas.clientWidth;
    if (stopped || !state.near || !width || width === state.width) return;
    state.width = width;
    state.task?.cancel();
    const [x, y, w] = canvas.dataset.box.split(",").map(Number);
    try {
      const page = await (await open(url)).getPage(Number(canvas.dataset.page));
      if (stopped || state.width !== width) return;
      const scale = (width / w) * Math.min(devicePixelRatio || 1, MAX_RATIO);
      const ratio = canvas.clientHeight / width;
      canvas.width = Math.round(w * scale);
      canvas.height = Math.round(canvas.width * ratio);
      const viewport = page.getViewport({ scale, offsetX: -x * scale, offsetY: -y * scale });
      state.task = page.render({ canvas, viewport });
      await state.task.promise;
      if (!stopped) done(true);
    } catch (error) {
      if (error?.name === "RenderingCancelledException") return;
      state.width = 0;
      if (!stopped) done(false);
    }
  }

  const near = new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) {
      const state = states.get(target);
      state.near = isIntersecting;
      if (isIntersecting) { draw(target); continue; }
      state.task?.cancel();
      state.width = 0;
      target.width = target.height = 0;
    }
  }, { root: host, rootMargin: "100% 0px" });
  const size = new ResizeObserver((entries) => entries.forEach((e) => draw(e.target)));

  for (const canvas of host.querySelectorAll("canvas")) {
    states.set(canvas, { near: false, width: 0, task: null });
    near.observe(canvas);
    size.observe(canvas);
  }
  return () => {
    stopped = true;
    near.disconnect();
    size.disconnect();
    for (const { task } of states.values()) task?.cancel();
  };
}
