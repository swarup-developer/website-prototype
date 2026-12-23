# Security Policy

## Reporting a Vulnerability
If you discover a security vulnerability in this repository, **please do not open a public issue** containing exploit details or credentials.

Instead, please report it privately using GitHub's **Security → Advisories → Report a vulnerability** tab (if enabled on the repository) or contact the repository maintainer directly.

## Important Reminder for Template Users
When using this prototype for your own website:
- **Always** generate a unique random `SESSION_SECRET` (`openssl rand -hex 32`) in `data/site.env`.
- Keep `COOKIE_SECURE=true` in production behind HTTPS.
- Keep `data/site.env`, `data/*.db`, SSH keys, and API tokens out of Git.
- Rotate any credential immediately if it is accidentally committed or shared.
