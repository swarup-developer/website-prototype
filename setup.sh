#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# Website Prototype - Interactive Local Setup Helper
# ------------------------------------------------------------------------------
# Helps you quickly configure data/site.env (with a random SESSION_SECRET) and
# optionally update basic branding in frontend/src/lib/site.config.ts,
# frontend/src/app.html, and src/db.rs.
# ==============================================================================

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

echo "=== Portfolio Website Prototype Setup ==="
echo

check_cmd() {
  if command -v "$1" >/dev/null 2>&1; then
    echo "  [ok] $1 found ($(command -v "$1"))"
  else
    echo "  [missing] $1 not found"
  fi
}

echo "Checking prerequisites:"
check_cmd bun
check_cmd cargo
check_cmd openssl
check_cmd python3
echo

# 1. Create data/site.env if missing
mkdir -p data data/uploads
if [ -f data/site.env ]; then
  echo "data/site.env already exists — leaving it untouched."
else
  cp deploy/site.env.example data/site.env
  if command -v openssl >/dev/null 2>&1; then
    SECRET="$(openssl rand -hex 32)"
  elif command -v python3 >/dev/null 2>&1; then
    SECRET="$(python3 -c 'import secrets; print(secrets.token_hex(32))')"
  else
    SECRET="replace-with-64-random-hex-chars"
  fi

  python3 - "$SECRET" <<'PYEOF'
import sys, pathlib
secret = sys.argv[1]
p = pathlib.Path("data/site.env")
text = p.read_text(encoding="utf-8")
text = text.replace("SITE_URL=https://example.com", "SITE_URL=http://127.0.0.1:8096")
text = text.replace("ALLOWED_ORIGIN=https://example.com", "ALLOWED_ORIGIN=http://127.0.0.1:8096")
text = text.replace("COOKIE_SECURE=true", "COOKIE_SECURE=false")
text = text.replace("SESSION_SECRET=replace-with-64-random-hex-chars", f"SESSION_SECRET={secret}")
p.write_text(text, encoding="utf-8")
PYEOF
  chmod 600 data/site.env
  echo "Created data/site.env configured for local HTTP with a fresh SESSION_SECRET."
fi
echo

# 2. Optional quick personalization
read -r -p "Do you want to personalize your name, domain, and email now? [y/N]: " DO_BRAND
if [[ "${DO_BRAND,,}" == "y" || "${DO_BRAND,,}" == "yes" ]]; then
  if ! command -v python3 >/dev/null 2>&1; then
    echo "python3 is required for automatic file updates. Edit frontend/src/lib/site.config.ts manually instead."
  else
    read -r -p "Full Name / Brand [Your Name]: " USER_NAME
    USER_NAME="${USER_NAME:-Your Name}"
    read -r -p "Role / Title [Software Developer]: " USER_ROLE
    USER_ROLE="${USER_ROLE:-Software Developer}"
    read -r -p "Domain without https:// [example.com]: " USER_DOMAIN
    USER_DOMAIN="${USER_DOMAIN:-example.com}"
    read -r -p "Public Email [contact@${USER_DOMAIN}]: " USER_EMAIL
    USER_EMAIL="${USER_EMAIL:-contact@${USER_DOMAIN}}"
    read -r -p "GitHub Username [your-username]: " USER_GH
    USER_GH="${USER_GH:-your-username}"

    python3 - "$USER_NAME" "$USER_ROLE" "$USER_DOMAIN" "$USER_EMAIL" "$USER_GH" <<'PYEOF'
import sys, pathlib
name, role, domain, email, gh = sys.argv[1:6]
url = f"https://{domain}"

def replace_in_file(path_str, pairs):
    p = pathlib.Path(path_str)
    if not p.exists():
        return
    orig = p.read_text(encoding="utf-8")
    text = orig
    for old, new in pairs:
        text = text.replace(old, new)
    if text != orig:
        p.write_text(text, encoding="utf-8")
        print(f"  Updated {path_str}")

def sq(val: str) -> str:
    return val.replace("\\", "\\\\").replace("'", "\\'")

replace_in_file("frontend/src/lib/site.config.ts", [
    ("name: 'Your Name'", f"name: '{sq(name)}'"),
    ("role: 'Software Developer'", f"role: '{sq(role)}'"),
    ("tagline: 'Software Developer | Web & Accessibility'", f"tagline: '{sq(role)}'"),
    ("domain: 'example.com'", f"domain: '{sq(domain)}'"),
    ("url: 'https://example.com'", f"url: '{sq(url)}'"),
    ("email: 'contact@example.com'", f"email: '{sq(email)}'"),
    ("https://github.com/your-username", f"https://github.com/{gh}"),
])

replace_in_file("frontend/src/app.html", [
    ("Your Name", name),
])

replace_in_file("src/db.rs", [
    ('"displayName": "Your Name"', f'"displayName": "{name.replace(chr(34), chr(92)+chr(34))}"'),
    ('"replyEmail": "contact@example.com"', f'"replyEmail": "{email.replace(chr(34), chr(92)+chr(34))}"'),
])
PYEOF
    echo "Personalization complete! You can fine-tune your bio, skills, and links anytime in frontend/src/lib/site.config.ts."
  fi
fi
echo

# 3. Optional frontend build
if command -v bun >/dev/null 2>&1; then
  read -r -p "Install dependencies and build the Svelte 5 frontend now? [y/N]: " DO_BUILD
  if [[ "${DO_BUILD,,}" == "y" || "${DO_BUILD,,}" == "yes" ]]; then
    (cd frontend && bun install && bun run build)
  fi
fi

echo
echo "=== Next Steps ==="
echo "1. Build & start the Rust backend:"
echo "     set -a && source data/site.env && set +a && cargo run --release"
echo "2. In another terminal, generate your one-time admin setup link:"
echo "     set -a && source data/site.env && set +a && ./target/release/website-prototype --create-setup-link"
echo "3. Open the printed SETUP_URL in your browser to create your Admin account."
echo
echo "Tip: Want help customizing everything? See docs/CUSTOMIZATION.md and docs/AI_SETUP_PROMPT.md."
