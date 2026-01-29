# Composant CardDisplay

## Description
Le composant `CardDisplay` est un composant réutilisable pour afficher les cartes de jeu dans la collection. Il affiche:
- L'image de la carte (via `icon_path`)
- Le label (nom de la carte) en bas
- Le niveau et le type avec une couleur basée sur la rareté
- Une bordure colorée selon la rareté de la carte

## Utilisation

### Importer le module
```rust
use crate::ui::components::card_display::{spawn_card, Rarity};
```

### Utiliser dans un parent (avec ChildBuilder)
```rust
parent.with_children(|grid| {
    spawn_card(
        grid,
        &asset_server,
        1,                              // id
        "Archer".to_string(),          // label
        5,                              // level
        "troupe".to_string(),          // card_type
        Rarity::from_string("commune"), // rarity
        "cards/archer.png".to_string(), // icon_path
        Val::Px(120.0),                // width
        Val::Px(160.0),                // height
    );
});
```

## Propriétés de Rarity

### Couleurs par rareté
- **Commune**: Gris (0.7, 0.7, 0.7)
- **Rare**: Bleu (0.2, 0.5, 1.0)
- **Épique**: Violet (0.8, 0.2, 0.8)
- **Légendaire**: Or (1.0, 0.84, 0.0)

### Méthodes
- `Rarity::from_string(s: &str)` - Crée une Rarity à partir d'une chaîne
- `rarity.color()` - Retourne la couleur principale
- `rarity.glow_color()` - Retourne la couleur du glow (plus foncée)

## Exemple complet (Collection page)
```rust
let cards = vec![
    (1, "Archer", 1, "troupe", "commune", "cards/archer.png"),
    (2, "Prince", 1, "troupe", "epique", "cards/prince.png"),
    (3, "Princesse", 1, "troupe", "legendaire", "cards/princesse.png"),
];

for (id, label, level, card_type, rarity, icon_path) in cards {
    spawn_card(
        grid,
        &asset_server,
        id,
        label.to_string(),
        level,
        card_type.to_string(),
        Rarity::from_string(rarity),
        icon_path.to_string(),
        Val::Px(120.0),
        Val::Px(160.0),
    );
}
```

## Structure visuelle
```
┌─────────────────┐
│                 │
│    Image        │ 75% de la hauteur
│   (icon_path)   │
│                 │
├─────────────────┤
│  Label          │ 25% de la hauteur
│  Lvl X [type]   │
└─────────────────┘
```

La bordure est colorée selon la rareté et l'arrière-plan est semi-transparent noir.
