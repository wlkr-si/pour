import { execFileSync } from "node:child_process"
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs"
import { join } from "node:path"

const libraries = {
  atelier: {
    name: "Atelier",
    bio: "Studio notes on pigment, light and the surfaces in between.",
    boards: [
      {
        slug: "objects-in-color", title: "Objects in color", tags: "art,color,interiors",
        description: "From a bedroom in Arles to a single fold in a sheet of paper.",
        saves: [
          ["blue-hour.webp", "Blue Hour", "Let the darkest blue set the edge of the glass."],
          ["clay-study.webp", "Clay Study", "A warm relief catches a second, cooler shadow."],
          ["paper-weight.webp", "Paper Weight", "A fold is enough to divide the page."],
          ["bedroom.jpg", "The Bedroom, 1889", "Vincent van Gogh placed a cool wall behind the yellow bed.", "https://www.artic.edu/artworks/28560/the-bedroom"]
        ],
        note: "Try the same blue beside paper, burnt clay and yellow wood."
      },
      {
        slug: "material-studies", title: "Material studies", tags: "material,editorial,texture",
        description: "A kiln dial, woven reeds and a curl of polished metal.",
        saves: [
          ["kiln-signal.webp", "Kiln Signal", "Follow the needle around the red enamel face."],
          ["reed-panel.svg", "Reed Panel", "The weave changes direction along the seam."],
          ["silver-gel.svg", "Silver Gel", "A narrow highlight describes the whole curve."]
        ],
        note: "Turn the object until its edge almost disappears into the table.",
        colors: ["#862519", "#5a6864", "#e14c2f", "#899883", "#bac3c6"]
      }
    ]
  },
  mono: {
    name: "Mono",
    bio: "Interaction studies, from the first tap to a well-used shortcut.",
    boards: [
      {
        slug: "mobile-onboarding-flow", title: "Mobile onboarding", tags: "onboarding,mobile,nav",
        description: "Five screens from first launch to a populated library.",
        flow: "First run",
        saves: [
          ["welcome.webp", "Welcome", "Introduce the library with one example.", "Tap Get started."],
          ["handle-claim.webp", "Claim a handle", "Show availability beside the name.", "Choose a handle."],
          ["theme-pick.webp", "Choose a theme", "Keep the examples in place as the background changes.", "Select a theme."],
          ["import-saves.webp", "Import saves", "Leave a way to start with an empty collection.", "Choose a source or skip."],
          ["ready.webp", "Ready", "Preview where the first saves landed.", "Open the library."]
        ],
        note: "Give every step one decision and a way back."
      },
      {
        slug: "design-systems", title: "Design systems", tags: "typography,dark-mode,dashboard",
        description: "Three interface decisions that make a collection easier to scan.",
        saves: [
          ["masonry-card.webp", "Masonry card", "Keep the image tall and the credit line short."],
          ["command-bar.webp", "Command bar", "Line up shortcut labels at the trailing edge."],
          ["typography-scale.webp", "Type scale", "Compare the small caption with the largest heading."]
        ],
        note: "The label can be quiet when the image is doing the talking.",
        colors: ["#202224", "#777f79", "#d1d3cc", "#d6ee6d", "#f2f1ef"]
      }
    ]
  }
}

function publish(home, handle, origin) {
  const { name, bio, boards } = libraries[handle]
  function pour(...args) {
    const result = execFileSync(process.env.POUR_BIN, [...args, "--json"], {
      env: { ...process.env, POUR_HOME:home }, encoding:"utf8", timeout:60000
    })
    return JSON.parse(result)
  }
  pour("init", "--handle", handle, "--display-name", name, "--bio", bio, "--node-url", origin)
  for (const { slug, title, description, tags, saves, flow, note, colors } of boards) {
    pour("board", "create", slug, "--title", title, "--description", description, "--tags", tags)
    if (flow) pour("flow", "create", slug, "onboarding", "--title", flow, "--app-name", "Fieldnote", "--tags", tags)
    for (const [file, label, caption, extra] of saves) {
      const source = join(process.env.POUR_APP_DIR, "site", file === "bedroom.jpg" ? "" : "portfolio", file)
      const url = !flow && extra ? ["--source-url", extra] : []
      const { item } = pour("save", source, "--board", slug, "--title", label, "--caption", caption, "--tags", tags, ...url)
      if (flow) pour("flow", "add-step", slug, "onboarding", item.id, "--screen-name", label, "--caption", caption, "--interaction", extra)
    }
    pour("note", note, "--board", slug, "--author", name, "--tags", "studio-notes")
    if (colors) {
      const path = join(home, "boards", slug, "styleguide.json")
      writeFileSync(path, JSON.stringify({
        colors, fonts:["Geist", "Geist Mono"], type_scale:["Heading 32px", "Body 16px", "Label 12px"],
        radii:["4px", "12px"], spacing:["4px", "8px", "16px", "32px"]
      }))
      pour("styleguide", path, "--board", slug, "--title", title + " tokens", "--tags", "styleguide,typography")
    }
    pour("board", "publish", slug)
  }
  pour("profile", "--pin-boards", boards[0].slug)
}

function account(home, node_url) {
  const read = path => JSON.parse(readFileSync(join(home, path), "utf8"))
  const { handle, display_name, bio, pinned_boards, updated_at } = read("pour.json")
  const shared = { handle, node_url, bio, sheets:true }
  const boards = libraries[handle].boards.map(({ slug }) => {
    const { title, description, tags, items, flows, visibility } = read("boards/" + slug + "/board.json")
    if (visibility !== "public") throw Error("Unpublished showcase board")
    const kinds = [...new Set(items.map(item => item.kind))]
    if (flows.length) kinds.push("flow")
    return {
      ...shared, slug, title, description, updated_at, kinds,
      tags:[...new Set([...tags, ...items.flatMap(item => item.tags)])],
      thumbnails:items.filter(item => item.kind === "save").map(item => node_url + "/thumbs/" + item.hash),
      palette:items.flatMap(item => item.palette), item_count:items.length, flow_count:flows.length
    }
  })
  return { subject:"showcase-" + handle, challenge:"", profile:{ ...shared, display_name, pinned_boards, boards, verified:true } }
}

export function seed(data, nodes) {
  const marker = join(data, "seed-v1")
  if (existsSync(marker)) return
  const registry = join(data, "registry", "registry")
  mkdirSync(registry, { recursive:true })
  mkdirSync(join(data, "nodes"), { recursive:true })
  const stage = mkdtempSync(join(data, ".seed-"))
  try {
    for (const { handle, url, home } of nodes) {
      const record = join(registry, handle + ".json")
      if (!existsSync(home)) {
        if (existsSync(record)) throw Error("Showcase handle already registered")
        const temp = join(stage, handle)
        mkdirSync(temp)
        publish(temp, handle, url.origin)
        renameSync(temp, home)
      }
      if (!existsSync(record)) {
        const path = join(stage, handle + ".json")
        writeFileSync(path, JSON.stringify(account(home, url.href.replace(/\/$/, ""))))
        renameSync(path, record)
      }
    }
    writeFileSync(marker, "")
  } finally {
    rmSync(stage, { recursive:true, force:true })
  }
}
