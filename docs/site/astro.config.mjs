import starlight from "@astrojs/starlight";
import catppuccin from "@catppuccin/starlight";
import { defineConfig } from "astro/config";

import { guide, sidebar } from "./guide.mjs";

export default defineConfig({
  site: "https://dr460nf1r3.github.io",
  base: "/drakeflake",
  integrations: [
    guide(),
    starlight({
      title: "DrakeFlake",
      description:
        "NixOS, tamed. User guide for DrakeFlake, a desktop app to search and change the NixOS and Home Manager options, packages and flake inputs of your system flake.",
      logo: { src: "../src/images/drakeflake.svg" },
      social: [
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/dr460nf1r3/drakeflake",
        },
      ],
      sidebar: sidebar(),
      plugins: [
        catppuccin({
          dark: { flavor: "mocha", accent: "mauve" },
          light: { flavor: "latte", accent: "mauve" },
        }),
      ],
    }),
  ],
});
