<h1 align="center">Cavalry Animate Pro - 2D Motion Design and Animation Suite for Windows 10/11</h1>

<p align="center"><i>A 2D animation and motion design application built around procedural rigging, a keyframe timeline, and particle systems. Motion designers and broadcast graphics teams use it to build animated spots, titles, and explainer visuals that stay editable from first draft to final render.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2563eb?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Cavalry Animate Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://team-red2008.github.io/cavalry-animate-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Cavalry Animate Pro

Cavalry Animate Pro is a 2D animation and motion design tool from Scene Group, made for Windows desktops. Where traditional frame-based animation software asks you to draw or position every element by hand, this one leans on procedural rigging and reusable assets, so a rig you build once can drive dozens of scenes. It also renders and plays back in real time, which changes how quickly you can judge timing and motion.

The program was built for people who produce motion graphics on a schedule: broadcast packages, social spots, product launch clips, and title sequences. It reads common image, video, and vector assets, exports animated sequences and video files for editing or delivery, and sits comfortably next to a compositor or a non-linear editor in the same pipeline. Windows users typically keep it open alongside their editing software rather than using it as a replacement for it.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, version 1909 or later) | Windows 11 (64-bit, current release) |
| CPU | Quad-core Intel or AMD, 2.5 GHz | 8-core Intel or AMD, 3.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU with 4 GB VRAM or more |
| Storage | 2 GB free for installation | SSD with 10 GB free for project cache |
| Real-time playback | 1080p at 24 fps on a single scene | 4K playback with GPU acceleration enabled |

## What It Does

* Rigs 2D characters and objects with procedural controls so a single setup drives repeated poses and movements.
* Animates properties on a keyframe timeline with easing curves, holds, and layer-based timing edits.
* Emits particle systems for sparks, dust, confetti, and other repeated elements that respond to scene parameters.
* Plays back animation in real time inside the viewport so timing decisions happen before rendering.
* Imports images, vector artwork, and video clips as source layers for scenes and compositions.
* Exports finished animation as video files or image sequences for editing and delivery.
* Reuses assets and rigs across projects so a house style stays consistent from one spot to the next.

## Why It's Useful

Anyone who has animated a logo by hand knows the slow part: nudging keyframes frame by frame and re-rendering to see whether the timing feels right. Cavalry Animate Pro removes most of that loop. Because playback happens live in the viewport, you see the bounce, the overshoot, or the pause as you create it, and you can adjust before committing to a render. That alone shortens a revision cycle from an afternoon to a coffee break.

Rigging is the other place it pays off. A broadcast team that ships a weekly graphics package does not want to rebuild the same lower third every episode. Procedural rigs let one person set up the structure once and let others swap text, colors, and footage without touching the underlying animation. The result is consistency without copy-paste drift.

Particles are where hand animation usually gives up. Hundreds of small elements moving with slight variation are tedious to key by hand and easy to make look uniform. The particle system handles that repetition and lets you tune density and motion as scene settings rather than individual keyframes, which keeps a dust puff or a burst of confetti editable late in the project.

## Getting Started

1. Download the Cavalry Animate Pro installer for Windows and run it, accepting the default install location unless you have a reason to change it.
2. Launch the app and sign in or activate your license when prompted on the welcome screen.
3. Open Edit > Preferences and set the project cache folder to a location on your fastest drive.
4. Create a new scene from File > New, then drag an image or vector file from Explorer onto the canvas to place your first layer.
5. Press the play button under the timeline to confirm real-time playback runs smoothly, and adjust the resolution setting if it does not.

## Common Tasks

**Animate a logo reveal.** Import the logo as a vector layer, set a scale keyframe at frame 1 and another at frame 24, then open the curve editor to add ease-out. Press play to check the timing before exporting.

**Rig a character for a short scene.** Use the rigging panel to define bones or control points over the artwork, then parent the layers to those controls. Once the rig is bound, dragging a control moves the whole limb instead of one layer.

**Add a particle burst behind a title.** Add a particle emitter from the layer menu, set the emission shape to burst, and tune count and velocity in the emitter settings. Playback shows the result live, so you can adjust timing against the title animation.

**Export a finished spot for editing.** Choose File > Export, pick a video format and resolution, and set the frame range to match the scene. Render to a folder your editor can reach, then import the file into your editing timeline.

## FAQ

### Does Cavalry Animate Pro support GPU acceleration for playback and rendering?

Yes. When a supported graphics card is present, the app uses it to accelerate viewport playback and final rendering, which matters most on 4K scenes and heavy particle setups. You can check the active renderer in Preferences under the performance tab.

### Can I reuse a rig across multiple scenes or projects?

Rigs and assets can be saved to a library and pulled into new scenes. That is the main reason teams build a house rig once rather than rebuilding it for each deliverable.

### What file formats can I import as source artwork?

The app accepts common raster images, vector artwork, and video clips as layers. Vector files stay editable at any scale, which is why logo and title work usually starts from vectors.

### Does the app work alongside Adobe After Effects or a video editor?

It is designed to fit into an existing pipeline rather than replace one. Typical setups export rendered video or image sequences and finish the edit in a non-linear editor or compositor.

## Notes

Cavalry is a product of Scene Group. Windows is a trademark of Microsoft Corporation. Feature availability and system behavior may differ between releases; consult the vendor's documentation for the version you install.