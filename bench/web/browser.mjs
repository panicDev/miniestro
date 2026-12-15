// The browser a web field drives: Chrome (the default) or Firefox, by MINIESTRO_BENCH_WEB_BROWSER
// (the harness sets it for a Firefox field). FIREFOX.md says why miniestro's Firefox run is the one
// it is. It takes the environment, so browser.test.mjs checks it without a browser.
//
//   MINIESTRO_CHROME     the Chrome every tool drives (Chrome for Testing, pinned in CI)
//   MINIESTRO_FIREFOX    the Firefox miniestro drives (a pinned release in CI)

export function browserName(env = process.env) {
  const b = (env.MINIESTRO_BENCH_WEB_BROWSER || 'chrome').toLowerCase();
  if (b !== 'chrome' && b !== 'firefox') throw new Error(`MINIESTRO_BENCH_WEB_BROWSER is ${b}: chrome or firefox`);
  return b;
}

export const isFirefox = (env = process.env) => browserName(env) === 'firefox';
