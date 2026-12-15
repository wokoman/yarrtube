// A stand-in OpenRouter Decisions API for the end-to-end suite: lists the
// decision models and answers each `noul` question with a probability. Every
// daemon is started with a key, pointed here.
import { createServer } from 'node:http'

/** The key every daemon is started with. */
export const STUB_API_KEY = 'e2e-openrouter-key'

export const MODELS = [
  { id: 'nace-ai/drex-max-v2', name: 'Nace Drex Max v2', context_length: 128000 },
  { id: 'typesafe/jev-1.14', name: 'JEV 1.14', context_length: 131072 },
]

/** Starts a stub on `port` (every interface, so a container can reach it). */
export function startOpenRouterStub(port) {
  const server = createServer((req, res) => {
    if (req.headers.authorization !== `Bearer ${STUB_API_KEY}`) {
      return json(res, { error: { message: 'Invalid API key' } }, 401)
    }
    const { pathname, searchParams } = new URL(req.url, 'http://stub')
    if (
      req.method === 'GET' &&
      pathname === '/models' &&
      searchParams.get('output_modalities') === 'decisions'
    ) {
      return json(res, { data: MODELS })
    }
    if (req.method === 'POST' && pathname === '/decisions') {
      return readJson(req).then((body) => {
        const answers = Object.fromEntries(
          Object.keys(body.questions ?? {}).map((key) => [
            key,
            { type: 'noul', noul: 0.9, confidence: 0.9 },
          ]),
        )
        json(res, {
          answers,
          usage: { input_tokens: 100, output_tokens: 10, cost: 0.0001 },
        })
      })
    }
    json(res, { error: { message: `no ${req.method} ${pathname}` } }, 404)
  })
  return new Promise((resolve) => {
    server.listen(port, '0.0.0.0', () =>
      resolve({ port, close: () => new Promise((done) => server.close(done)) }),
    )
  })
}

function readJson(req) {
  return new Promise((resolve) => {
    let body = ''
    req.on('data', (chunk) => (body += chunk))
    req.on('end', () => resolve(JSON.parse(body || '{}')))
  })
}

function json(res, body, status = 200) {
  res.writeHead(status, { 'Content-Type': 'application/json' }).end(JSON.stringify(body))
}
