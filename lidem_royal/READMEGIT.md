C'est une excellente pratique. Le **`git stash`** est ta "boîte à gants" : tu y ranges tes modifications actuelles pour que ton dossier soit propre, tu fais tes manipulations, et tu récupères tes notes après.

Voici la procédure sécurisée pour récupérer le code de ta collègue sans perdre tes modifications en cours.

### 1. Procédure sécurisée avec le "Stash"

Tape ces commandes dans l'ordre :

```bash
# 1. Met tes modifs actuelles de côté
git stash

# 2. Retourne sur le main et récupère le code de ta collègue
git checkout main
git pull origin main

# 3. Retourne sur ta branche
git checkout sm-loic-setup

# 4. Fusionne le code du main (le code de ta collègue) dans ta branche
git merge main

# 5. Récupère tes modifs que tu avais mises de côté
git stash pop

```

> **Note :** Si après le `git stash pop`, Git affiche des messages en rouge, c'est un "conflit". Cela veut dire que vous avez modifié la même ligne. Il suffira d'ouvrir le fichier, de choisir quelle version garder, et de sauvegarder.

---

### 2. Le "Pense-Bête" Git Complet pour l'équipe (Version Pro)

Copie et envoie ce guide à tes collègues. Il inclut maintenant la gestion des modifications en cours.

---

#### 🚀 GUIDE DE SURVIE GIT - ÉQUIPE LIDEM ROYAL

**A. Je veux récupérer le code de mes collègues (sans perdre mon travail) :**

```bash
git stash                      # Je cache mes modifs
git checkout main              # Je vais sur le main
git pull origin main           # Je télécharge le nouveau code
git checkout MA-BRANCHE        # Je reviens sur ma branche
git merge main                 # Je fusionne le code des autres chez moi
git stash pop                  # Je récupère mes modifs

```

**B. Je veux envoyer mon travail :**

```bash
git add .
git commit -m "Description de la tâche terminée"
git push origin MA-BRANCHE

```

**C. Les commandes de secours :**

* `git status` : Pour savoir où j'en suis.
* `git stash list` : Pour voir ce que j'ai mis de côté.
* `git merge --abort` : **S.O.S** si le merge se passe mal et que je veux tout annuler.

