# Third-party notices

ndekoui-rs is written in Rust for this repository. These parts translate, adapt or include work from other open-source projects, whose licences ask for the lines below to stay with the code.

## MIT License

| Project | Copyright | Used for |
| --- | --- | --- |
| [Motion Primitives](https://github.com/ibelick/motion-primitives) | Copyright (c) 2024 ibelick | motion components (`registry/<flavour>/core`) and docs examples |
| [Origin UI](https://github.com/origin-space/originui) | Copyright (c) 2025 Origin UI | compositions (`registry/<flavour>/components`), from its MIT versions up to commit `921a9b2e` |
| [prompt-kit](https://github.com/ibelick/prompt-kit) | Copyright (c) 2025 Julien Thibeaut | chat primitives (`registry/<flavour>/ui/chat_*`) |
| [Hugeicons](https://github.com/hugeicons/hugeicons) | Copyright (c) 2025 Hugeicons | icon drawings (`crates/<flavour>/src/icons/generated.rs`) |
| [Tailark Blocks](https://github.com/tailark/blocks) | Copyright (c) 2025 Irung | the bar of `navbar-21` (`registry/<flavour>/components/navbar/parts/mega_header.rs`), from commit `81396981` |
| [LobeHub Icons](https://github.com/lobehub/lobe-icons) | Copyright (c) LobeHub | some brand marks (`registry/<flavour>/lib/brand_logos.rs`) |
| [Motion](https://github.com/motiondivision/motion) | Copyright (c) 2024 Motion B.V. | motion math (`crates/core/src/motion`) |
| [Base UI](https://github.com/mui/base-ui) | Copyright (c) 2019 Material-UI SAS | behaviour of the headless parts (`crates`) |
| [Floating UI](https://github.com/floating-ui/floating-ui) | Copyright (c) 2021-present Floating UI contributors | positioning (`crates/core/src/position`) |
| [tailwind-merge](https://github.com/dcastil/tailwind-merge) | Copyright (c) 2021 Dany Castillo | class merge (`crates/core/src/merge`) |
| [React DayPicker](https://github.com/gpbl/react-day-picker) | Copyright (c) 2014-2025 Giampaolo Bellavite <io@gpbl.dev> and contributors | calendar (`crates/core/src/day_picker`) |
| [dnd-kit](https://github.com/clauderic/dnd-kit) | Copyright (c) 2021, Claudéric Demers | drag and drop (`crates/core/src/dnd.rs`) |
| [Headless Tree](https://github.com/lukasbach/headless-tree) | Copyright (c) 2023 Lukas Bach | tree (`crates/core/src/tree.rs`) |
| [use-stick-to-bottom](https://github.com/samdenty/use-stick-to-bottom) | Copyright (c) 2024 - present StackBlitz | chat scrolling (`crates/core/src/stick_to_bottom.rs`) |
| [use-mask-input](https://github.com/eduardoborges/use-mask-input) | Copyright (c) 2025 Eduardo Borges | input masks (`crates/core/src/input_mask.rs`) |
| [Inputmask](https://github.com/RobinHerbots/Inputmask) | Copyright (c) Robin Herbots | input masks (`crates/core/src/input_mask.rs`) |
| [react-payment-inputs](https://www.npmjs.com/package/react-payment-inputs) | Copyright (c) Medipass Solutions Pty. Ltd. | card fields (`crates/core/src/payment_card`) |
| [cmdk](https://github.com/pacocoursey/cmdk) | Copyright (c) 2022 Paco Coursey | command ranking (`crates/core/src/command.rs`) |
| [cobe](https://github.com/shuding/cobe) | Copyright (c) 2021 Shu Ding | globe shaders (`crates/core/src/globe.rs`) |
| [dotted-map](https://github.com/NTag/dotted-map) | Copyright (c) 2021 Basile Bruneau | land grid of `motion-dotted-map` |
| [country-flag-icons](https://gitlab.com/catamphetamine/country-flag-icons) | Copyright (c) 2020 @catamphetamine <purecatamphetamine@gmail.com> | flags of `input-47` |
| [libphonenumber-js](https://gitlab.com/catamphetamine/libphonenumber-js) | Copyright (c) 2016 @catamphetamine <purecatamphetamine@gmail.com> | calling codes of `input-47` |
| [rust-ui](https://github.com/rust-ui/ui) | Copyright (c) 2026 Max Wells | digit groups of `input-47` |

Motion's cubic Bézier easing is itself modified from Gaëtan Renaudeau's [bezier-easing](https://github.com/gre/bezier-easing), under the same licence.

```text
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Apache License 2.0

[React Spectrum](https://github.com/adobe/react-spectrum), Copyright 2019 and 2020 Adobe: the date, list and press parts (`aria_*`, `description.rs` and `live_announcer.rs` in `crates`) and the scroll lock of `motion-dialog`. They were rewritten in Rust. The full text is in `LICENSES/Apache-2.0.txt`.

## SIL Open Font License 1.1

[Geist](https://github.com/vercel/geist-font), Copyright (c) 2023 Vercel, in collaboration with basement.studio: the fonts of the GPUI gallery (`gpui/gallery/fonts`). The full text is in `gpui/gallery/fonts/OFL.txt`.

## CC0 1.0

[Simple Icons](https://github.com/simple-icons/simple-icons): the other brand marks (`registry/<flavour>/lib/brand_logos.rs`) and the Leptos mark of the site.

[Ferris the crab](https://rustacean.net), drawn by Karen Rustad Tölva, is also dedicated to the public domain under CC0 1.0: the figure of the site's home page (`gallery/shared/ferris.svg`).

The recordings of `gallery/dioxus/public/audio` are dedicated to the public domain under CC0 1.0 and were shortened: "Drops", "Parallel Universe" and "Road In The Forest" by Andrewkn, "Piano Minimalist" by nome_diva, "frozen fjords only guitar" by mareproduction and "Real Chill Beat" by Seth_Makes_Sounds, all from [Freesound](https://freesound.org). So are the two voice messages, "Woman Leaving a Phone Message" by Sample_Me and "a girl describing love tiredly" by buggly. The chapter of "Three Men in a Boat" by Jerome K. Jerome is read by Nick Bulka for [LibriVox](https://librivox.org), in the public domain.

The clips of `gallery/dioxus/public/videos`, the portraits of `gallery/dioxus/public/images/people` except the ones listed below, the scenes 01, 02, 03, 05 and 08 of `gallery/dioxus/public/images/scenes` and the album covers "Harbour Lights Out", "Orchard Radio", "Static Bloom", "Harbour light", "Seven chimneys" and "Orchard in March" come from [Mixkit](https://mixkit.co) under its [Stock Video Free License](https://mixkit.co/license/), not under the MIT License of this project. They illustrate the site only: no installed item contains them. The names and roles shown beside the portraits are invented.

The other scenes and covers come from [Wikimedia Commons](https://commons.wikimedia.org): scenes 04 and 06 and the cover "Salt road" by Z3lvs, the cover "Low tide" by an unnamed author and the cover "Glasshouse Hours" by Nagarjunan A under CC0 1.0, scene 07 and the cover "Paper lanterns" by the National Park Service in the public domain.

In `gallery/dioxus/public/images/samples`, eight photographs come from [StockSnap](https://stocksnap.io) under CC0 1.0: `attic` by Breather, `bath` by Authentic Stock, `bedroom` by Mary Whitney, `kitchen` by Jordan Sanchez, `living` by Joshua Ness, `loft` by Jay Mantri, `studio` by Dan Gold and `terrace` by Tarren Bailey.

The others come from [Unsplash](https://unsplash.com) under the [Unsplash License](https://unsplash.com/license), not under the MIT License of this project: `barn` by Philipp Reiner, `boat` by Wes Carr, `cabin` by Alexander Shustov, `desk` by Craig Garner, `farmhouse` by Chris Adams, `ferry` by Fré Sonneveld, `fog` by Michal Kubicek, `hands` by Alejandro Escamilla, `hut` by Matteo Minelli, `lantern` by Matthew Skinner, `machines` by Florian Klauer, `marigold` by Rick Waalders, `orchard` by Rula Sibai, `rain` by Riley Briggs, `river` by Paul Jarvis, `road` by Alex Talmon, `snow` by Sylwia Bartyzel and `train` by Tiago Gerken. They illustrate the site only: no installed item contains them.

In `gallery/dioxus/public/images/people`, eight portraits come from [Unsplash](https://unsplash.com) under the [Unsplash License](https://unsplash.com/license), not under the MIT License of this project: `w1` by Roksolana Zasiadko, `w2` by Alexander Shustov, `w3` by Benjamin Combs, `w4` by hieu le, `w5` by Lechon Kirb, `w6` by Abigail Keenan, `m3` by Gonzalo Poblete and `m4` by Matthew Wiebe.

In `gallery/dioxus/public/images/samples`, these photographs come from Unsplash under the same license: `typewriter` by Sergey Zolkin, `mug` by Shyamanta Baruah, `clock` by petradr, `watch` by Sonja Langford, `reader` by James Tarbotton, `scarf` by Eli DeFaria, `raincoat` by Jordan Sanchez, `backpack` by Steven Lewis, `berries` by Devin Rajaram, `canoe` by Roberto Nickson, `fern` by John French, `salt` by Roger Burkhard, `kiln` by Sebastian Boguszewicz and `slip` by Matthew Wiebe.

The marks of `gallery/dioxus/public/images/agents` belong to their owners and name the model a sample agent runs on.

## fdlibm

The sine and cosine of `crates/core/src/js.rs` port V8's `src/base/ieee754.cc`, itself from fdlibm:

```text
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunSoft, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
```

## Trademarks

Every brand mark, those of Leptos and Dioxus included, belongs to its owner and is shown only to name the tool. No brand endorses ndekoui.
