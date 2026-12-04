#!/usr/bin/env bash
# Déploie (ou met à jour) la webapp du lycée sur le VPS Raw Studio.
# À lancer SUR LE VPS, depuis ton utilisateur habituel :  sudo bash deploy.sh
# Relançable autant de fois que tu veux : 1re fois = installation, ensuite = mise à jour.
set -euo pipefail

# ---------- Réglages ----------
DOMAIN="quinet.raw-studio.eu"                     # sous-domaine du site
REPO="git@github.com:Delta-Azura/webapp.git"
APP_DIR="/srv/webapp"                             # où le code est cloné sur le VPS
APP_USER="webapp"                                 # utilisateur système qui fait tourner le site
ADDR="127.0.0.1:3000"                             # 8080 est déjà pris par le site Raw Studio
VPS_IP="51.75.17.13"
# ------------------------------

DEPLOY_USER="${SUDO_USER:-}"
if [[ $EUID -ne 0 || -z "$DEPLOY_USER" || "$DEPLOY_USER" == "root" ]]; then
  echo "Lance-le avec sudo depuis ton utilisateur normal : sudo bash deploy.sh"
  exit 1
fi
as_user() { sudo -u "$DEPLOY_USER" -H bash -lc "$1"; }

echo "==> 1. Vérification du DNS"
if ! getent ahostsv4 "$DOMAIN" | grep -q "$VPS_IP"; then
  echo "ATTENTION : $DOMAIN ne pointe pas (encore) vers $VPS_IP."
  echo "Ajoute un enregistrement A chez OVH, sinon Caddy ne pourra pas obtenir le certificat HTTPS."
  read -rp "Continuer quand même ? [o/N] " answer
  [[ "$answer" == "o" ]] || exit 1
fi

echo "==> 2. Paquets nécessaires"
apt-get update -qq
apt-get install -y -qq build-essential git curl > /dev/null

echo "==> 3. Rust (pour $DEPLOY_USER)"
if ! as_user 'command -v cargo' > /dev/null; then
  as_user 'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal'
fi

echo "==> 4. Utilisateur système $APP_USER"
id "$APP_USER" &> /dev/null || useradd --system --no-create-home --shell /usr/sbin/nologin "$APP_USER"
usermod -aG "$APP_USER" "$DEPLOY_USER"

echo "==> 5. Récupération du code"
if ! as_user "git ls-remote $REPO" > /dev/null 2>&1; then
  echo "Le VPS n'a pas accès à $REPO."
  echo "Ajoute la clé publique de $DEPLOY_USER (~/.ssh/id_ed25519.pub) en 'Deploy key' du dépôt sur GitHub, puis relance."
  exit 1
fi
if [[ -d "$APP_DIR/.git" ]]; then
  as_user "git -C $APP_DIR pull --ff-only"
else
  mkdir -p "$APP_DIR"
  chown "$DEPLOY_USER:$DEPLOY_USER" "$APP_DIR"
  as_user "git clone $REPO $APP_DIR"
fi

echo "==> 6. Compilation (peut prendre quelques minutes la 1re fois)"
as_user "cd $APP_DIR && cargo build --release"

echo "==> 7. Droits sur le dossier des livrets"
# Le site doit pouvoir écrire dans templates/pdf (page admin), et nulle part ailleurs.
chgrp -R "$APP_USER" "$APP_DIR/templates/pdf"
chmod 2775 "$APP_DIR/templates/pdf"
chmod -R g+w "$APP_DIR/templates/pdf"

echo "==> 8. Mot de passe admin"
if [[ ! -f /etc/webapp.env ]]; then
  read -rsp "Choisis le mot de passe de la page admin : " password; echo
  [[ -n "$password" ]] || { echo "Mot de passe vide, arrêt."; exit 1; }
  printf 'ADMIN_PASSWORD=%s\nADDR=%s\n' "$password" "$ADDR" > /etc/webapp.env
  chmod 600 /etc/webapp.env
else
  echo "Déjà défini dans /etc/webapp.env (supprime ce fichier pour le changer)."
fi

echo "==> 9. Service systemd"
cat > /etc/systemd/system/webapp.service <<EOF
[Unit]
Description=Site d'accueil du lycée Edgar Quinet
After=network.target

[Service]
User=$APP_USER
Group=$APP_USER
WorkingDirectory=$APP_DIR
EnvironmentFile=/etc/webapp.env
ExecStart=$APP_DIR/target/release/webapp
Restart=on-failure
UMask=0002
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=$APP_DIR/templates/pdf

[Install]
WantedBy=multi-user.target
EOF
systemctl daemon-reload
systemctl enable webapp > /dev/null
systemctl restart webapp

echo "==> 10. Caddy"
if ! grep -q "^$DOMAIN" /etc/caddy/Caddyfile; then
  cp /etc/caddy/Caddyfile "/etc/caddy/Caddyfile.bak.$(date +%s)"
  cat >> /etc/caddy/Caddyfile <<EOF

$DOMAIN {
	encode gzip
	reverse_proxy $ADDR
}
EOF
fi
caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile > /dev/null
systemctl reload caddy

echo "==> 11. Vérification"
sleep 2
code=$(curl -s -o /dev/null -w '%{http_code}' "http://$ADDR/")
if [[ "$code" == "200" ]]; then
  echo "OK : le site répond. https://$DOMAIN  (admin : https://$DOMAIN/admin)"
else
  echo "Le site ne répond pas (code $code). Logs : journalctl -u webapp -n 50"
  exit 1
fi
