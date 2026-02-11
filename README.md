# bunny-line 🐰

Fast and secure LINE webhook signature verification
using Rust + WebAssembly.

## Features
- ⚡ Very fast (Rust)
- 🔐 Correct HMAC-SHA256
- 🧠 Works with Node, Bun, Elysia
- 📦 Tiny (~40KB)

## Install
npm install bunny-line
bun add bunny-line

## Usage
```ts
import { verifySignature } from 'bunny-line'

const ok = verifySignature(
  process.env.LINE_CHANNEL_SECRET!,
  rawBody,              // Buffer | Uint8Array
  signatureFromHeader   // string
)

if (!ok) {
  throw new Error('Invalid LINE signature')
}
```

## Development

### Build WASM

go to root directory
```bash
wasm-pack build crates/wasm \
  --target bundler \
  --out-dir ../../bindings/node/npm
```

or Inline
```bash
wasm-pack build crates/wasm --target nodejs --out-dir ../../bindings/node/npm
```

```bash
cd bindings/node
npm pack
```

Test locally
```bash
bun add ./bindings/node
```