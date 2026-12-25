---
lesson: ao321-graph-editor
title: "The graph editor — compound cards on a canvas"
---

# The graph editor — compound cards on a canvas

The video script of lesson ao321-graph-editor (course AO321). The facts are those of
guip/README.md and wfgr/README.md. Each scene's `visual` block is what the video build draws; the
`at` numbers are the narration's sentences, counted from 1.

## 1. slide: Cards on a canvas

**Shows:** The title "The graph editor" and a canvas with connected steps.

**Narration:** The graph editor builds compound cards on a canvas: steps as boxes, their order as arrows.

```visual
layout: title
title: "The graph editor"
blocks:
- {type: lead, text: "compound cards on a canvas", at: 1}
```

## 2. slide: Building a card

**Shows:** The family's command palette; steps dragged onto the canvas and connected; parameters as literals or variables.

**Narration:** You take commands from the family's command palette and place them as steps. You connect them to set their order. Each step's parameters are set either as literal values or as variables of the card, so the card can be reused with other values.

```visual
blocks:
- type: bullets
  items:
  - {text: "steps from the command palette", at: 1}
  - {text: "connected to set their order", at: 2}
  - {text: "parameters: literals or variables", at: 3}
```

## 3. slide: The daemon guards the card

**Shows:** A save refused: the card does not parse, or its kind would change.

**Narration:** When you save, the daemon checks the card. A card that does not parse is refused. So is a save that would change the card's kind — a compound stays a compound. What is stored is always a card the engine can run.

```visual
blocks:
- {type: statement, text: "A save that does not parse, or changes the kind, is refused.", at: 1}
```

## 4. slide: What to remember

**Shows:** Three lines.

**Narration:** To remember: steps from the palette, connected on the canvas. Parameters as literals or variables. And the daemon only stores a valid card of the same kind.

```visual
blocks:
- type: bullets
  items:
  - {text: "palette → canvas → connections", at: 2}
  - {text: "literals or variables", at: 3}
  - {text: "only a valid card of the same kind is saved", at: 4}
```
