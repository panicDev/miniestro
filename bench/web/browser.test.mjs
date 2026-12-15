// browser.mjs's browser choice, without a browser: node --test bench/web/browser.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { browserName, isFirefox } from './browser.mjs';

test('Chrome unless Firefox is named, and nothing else', () => {
  assert.equal(browserName({}), 'chrome');
  assert.equal(browserName({ MINIESTRO_BENCH_WEB_BROWSER: 'Firefox' }), 'firefox');
  assert.throws(() => browserName({ MINIESTRO_BENCH_WEB_BROWSER: 'safari' }), /chrome or firefox/);
  assert.equal(isFirefox({}), false);
  assert.equal(isFirefox({ MINIESTRO_BENCH_WEB_BROWSER: 'firefox' }), true);
});
