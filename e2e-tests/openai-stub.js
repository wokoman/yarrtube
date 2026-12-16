// A stand-in OpenAI-compatible server for the end-to-end suite: answers the
// requests yarrtube makes to list the models it offers and its chat
// completions. Every daemon is started with a URL pointed here and a key.
import { createServer } from 'node:http'

/** The key every daemon is started with. */
export const STUB_API_KEY = 'e2e-openai-key'

/** What every chat completion answers. */
export const STUB_ANSWER = 'A chess video.'

export const MODELS = [
  { id: 'deepseek-v4.1-flash', max_input_tokens: 163840 },
  { id: 'glm-5.3-flash', context_length: 1048576 },
]

/** Starts a stub on `port` (every interface, so a container can reach it). */
export function startOpenAiStub(port) {
  const server = createServer((req, res) => {
    const { pathname } = new URL(req.url, 'http://stub')
    if (req.headers.authorization !== `Bearer ${STUB_API_KEY}`) {
      return json(res, error('invalid API key'), 401)
    }
    if (req.method === 'GET' && pathname === '/v1/models') {
      return json(res, { object: 'list', data: MODELS })
    }
    if (req.method === 'POST' && pathname === '/v1/chat/completions') {
      return json(res, {
        id: 'chatcmpl-e2e',
        object: 'chat.completion',
        choices: [{ index: 0, message: { role: 'assistant', content: STUB_ANSWER }, finish_reason: 'stop' }],
        usage: { prompt_tokens: 100, completion_tokens: 10, total_tokens: 110 },
      })
    }
    json(res, error(`no ${req.method} ${pathname}`), 404)
  })
  return new Promise((resolve) => {
    server.listen(port, '0.0.0.0', () =>
      resolve({ port, close: () => new Promise((done) => server.close(done)) }),
    )
  })
}

function error(message) {
  return { error: { message, type: 'invalid_request_error' } }
}

function json(res, body, status = 200) {
  res.writeHead(status, { 'Content-Type': 'application/json' }).end(JSON.stringify(body))
}
