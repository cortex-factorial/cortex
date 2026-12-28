---
name: web-threejs-scene
description: "Use when a ticket asks for a new 3D scene or visualization: lights, materials, camera, controls. Not for a slow scene (web-threejs-performance)."
version: 0.1.0
license: MIT
source: github.com/Impertio-Studio/Three.js-Claude-Skill-Package @ 6c190f0db9, their text unchanged, with our part in front
---

# web-threejs-scene

- three.js 0.186.1 (tool three); look at the result in the browser and say what you saw, or "not seen".
- A model of your own is made with the tool sculta, run from npm and never copied into the project (GPL-3.0-or-later): `npx -y sculta-3d@0.5.1 eval --strict --scene --out model.glb --render preview.png model.sculta`. It needs the network the first time, and Node 18 or newer.
- The file model.sculta holds one part a line, in metres, z up: `top = box(4, 2, 0.2) | move(0, 0, 2)`. The whole language: `npx -y sculta-3d@0.5.1 spec`. Good is exit 0 and `WT=ok` for each part; without `--scene` only the last part is saved. Look at preview.png, then load model.glb in the scene.
- Their text names other skills of their set: only web-threejs-scene, -renderer and -performance are here.

Their text: `references/source.md`.
