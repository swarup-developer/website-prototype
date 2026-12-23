# Contributing

Thank you for your interest in improving **Portfolio Website Prototype**!

## Ways to Contribute
- Report bugs or accessibility issues using the Issue Templates.
- Suggest features or improvements that make the template easier to use.
- Improve documentation or guides for non-technical and technical users.
- Submit focused pull requests with clean, readable code.

## Local Development
1. Fork and clone the repository.
2. Run `./setup.sh` (or follow the Quick Start section in [README.md](README.md)).
3. Run tests and verify the frontend build before submitting a PR:
   ```bash
   bun test tests/home.test.ts
   cd frontend && bun run build
   ```
4. If you modify Rust code under `src/`, run `cargo check` / `cargo build --release`.

## Guidelines
- Keep accessibility (keyboard navigation, semantic HTML, ARIA labels, contrast) a first-class priority.
- Keep the template free of personal data, hardcoded domains, or secret credentials.
- Make sure `data/site.env`, database files, and API keys are never committed.
