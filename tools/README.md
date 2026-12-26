# tools

Node generators that derive Rust sources from the official `@carbon/*` npm packages (versions pinned in `package.json`).

```bash
npm install
node gen_tokens.cjs   # palette_gen.rs, tokens_gen.rs (312 tokens x 4 themes), typography_gen.rs, docs/TOKENS.md
node gen_icons.cjs    # copies all 2,882 SVGs to assets/icons, generates icons_gen.rs (2,788 icons) and docs/ICONS.md
```
Fonts: IBM Plex WOFF (npm `@ibm/plex-sans`, `@ibm/plex-mono`) converted to TTF with `fontTools` (`TTFont(woff).flavor = None; save(ttf)`); egui requires TTF/OTF.
