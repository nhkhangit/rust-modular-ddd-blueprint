import http from 'k6/http';
import { check } from 'k6';

const port = Number(__ENV.PORT);
const rows = Number(__ENV.ROWS);
const endpoint = 'http://127.0.0.1:' + port + '/api/v1/catalog/articles/';
if (!Number.isInteger(port) || port < 1 || port > 65535 || !Number.isInteger(rows) || rows < 1) {
  throw new Error('Use bench/run.py to start a local instance and seed the articles');
}

export const options = {
  vus: Number(__ENV.VUS),
  duration: __ENV.STAGE_SECONDS + 's',
  summaryTrendStats: ['med', 'p(95)', 'p(99)', 'max'],
  thresholds: {
    http_req_duration: ['p(95)<20', 'p(99)<50'],
    http_req_failed: ['rate==0'],
    checks: ['rate==1'],
  },
  systemTags: ['name', 'status', 'method', 'scenario'],
  maxRedirects: 0,
};

export default function () {
  // The stride is coprime with both catalog sizes. Every VU traverses all slugs.
  const index = (__ITER * 7919 + __VU * 101) % rows;
  const slug = 'case-' + index;
  const response = http.get(endpoint + slug, {tags: {name: 'article-by-slug'}, timeout: '2s'});
  check(response, {
    'correct article': r => r.status === 200 && r.json('slug') === slug && r.json('id') === 'entry-' + index,
  });
}

export function handleSummary(data) {
  const m = data.metrics;
  const times = m.http_req_duration.values;
  const result = {
    requests: m.http_reqs.values.count,
    requests_per_s: Number(m.http_reqs.values.rate.toFixed(1)),
    http_error_rate: m.http_req_failed.values.rate,
    failed_checks: m.checks.values.fails,
    p50_ms: times.med,
    p95_ms: times['p(95)'],
    p99_ms: times['p(99)'],
    max_ms: times.max,
  };
  return {[__ENV.REPORT]: JSON.stringify(result, null, 2)};
}
