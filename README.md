# India Cyber Cafe — Rust Landing Page

A responsive, single-page landing website built with **Rust**, **Leptos (CSR)** and **WebAssembly**.

## Stack

- Rust + Leptos
- WebAssembly
- Trunk build tool
- Responsive custom CSS
- GitHub Actions + GitHub Pages

## Run locally

Install the Rust toolchain and Trunk, then:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve
```

## Production build

```bash
trunk build --release
```

The static site is generated in `dist/`.

## Deployment

Every push to `main` runs `.github/workflows/deploy.yml`, builds the Rust app to WebAssembly and deploys the `dist` directory to GitHub Pages.

GitHub Pages must use **GitHub Actions** as its build and deployment source.

## Live site

https://sanjay-devo.github.io/icc-landing-rust/

## Brand

India Cyber Cafe · Saffron `#FF9933` · Navy `#101F38`
