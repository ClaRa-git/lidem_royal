# lidem_royal


FRONT :
lidem_royal

BACK :
lidem_server

---

```markdown
#  Guide d'Installation et Lancement Rust (Bevy)

Ce guide permet d'installer Rust et de configurer l'environnement pour lancer le projet **lidem_royal**.

---

## 1. Installation de Rust
Si Rust n'est pas encore installé sur votre machine Linux, exécutez la commande suivante :

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

```

---

## 2. Configuration du PATH (Indispensable)

Si la commande `cargo` est introuvable après l'installation, exécutez ces deux étapes :

### Temporaire (pour ce terminal uniquement) :

```bash
export PATH="$HOME/.cargo/bin:$PATH"

```

### Permanent (pour ne plus avoir à le refaire) :

```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc && source ~/.bashrc

```

---

## 3. Vérification de l'installation

Vérifiez que Rust et Cargo sont bien accessibles :

```bash
cargo --version
rustc --version

```

---

## 4. Lancement du Projet

Une fois dans le dossier racine du projet (là où se trouve le fichier `Cargo.toml`), utilisez les commandes suivantes :

rajoute la dependencies: bevy = "0.18.0"

```bash
cargo init

```
### Compiler le projet (sans le lancer) :

```bash
sudo apt update
sudo apt install -y \
  pkg-config \
  libwayland-dev \
  libxkbcommon-dev \
  libudev-dev \
  libasound2-dev \
  libx11-dev \
  libxrandr-dev \
  libxi-dev \
  libxcursor-dev \
  libxinerama-dev

```

### Compiler le projet (sans le lancer) :

```bash
cargo build

```

### Compiler et Lancer le jeu :

```bash
cargo run

```

> **Note :** La première compilation avec **Bevy** peut prendre plusieurs minutes car elle télécharge et compile toutes les dépendances du moteur de jeu.

---

## 5. Maintenance

Pour mettre à jour Rust vers la version la plus récente :

```bash
rustup update

```

```

---