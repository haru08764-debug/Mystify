# Licence

This fork is distributed under the **GNU Affero General Public License v3.0**
(`LICENSE`).

Mystify, which this fork is built on, is MIT licensed. Its notice is kept
unchanged in `LICENSE-MIT`, and every file that came from it stays MIT
licensed; the fork as a whole is offered under the AGPL because of what it
adds.

## What comes from where

- **Mystify** (https://github.com/Angelydapeely56/Mystify), MIT. Everything
  that was there before this fork's own commits.
- **Spicy Lyrics** (https://github.com/Spikerko/spicy-lyrics), AGPL-3.0.
  None of its code is copied here. Its full-screen view of lyrics was
  watched, and the behaviour was written again in Rust: a line that has
  been sung leaves, the ones to come wait dimmer, the active line stays at
  full size, and the words are set large over a moving cover. The numbers
  (0.4 s transitions, 0.95 / 0.965 scales, 0.5 opacity) are the values that
  make that look, not copied code.
- **Kawarp** (https://github.com/better-lyrics/kawarp), MIT, the fluid
  background Spicy Lyrics uses through `@kawarp/core`. If its warping is
  ported here later, the port stays MIT with its notice.

If code from Spicy Lyrics is ever copied into this fork, the file it lands
in gets a header saying so, and this list gains that file.
