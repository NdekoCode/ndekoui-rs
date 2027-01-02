# registry

A registry of your own, with one item written for Leptos, Dioxus and GPUI. Copy this folder, and keep the frameworks you write for.

## Files

- `registry.json`: the list of the items. Each entry names one framework, its files, and the items it needs.
- `leptos`, `dioxus`, `gpui`: the source of the item, one folder per framework.

## Check it

`ndekoui build --dry-run` reads `registry.json` and every file it names, and says what is wrong.

## Share it

- **From GitHub**: push the folder as a public repository. `ndekoui add <owner>/<repository>/price-tag` installs the item, with nothing to host.
- **From a site**: `ndekoui build` writes the registry in `public/r`. Put that folder online, then name its address in a project:

  ```toml
  [package.metadata.ndekoui.registries]
  acme = "https://acme.dev/r"
  ```

  `ndekoui add @acme/price-tag` then installs the item.

The price tag needs `@ndeko/badge`: the command takes it from ndekoui.
